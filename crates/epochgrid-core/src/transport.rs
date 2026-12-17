use crate::{
    identity::{IdentityStore, verify},
    wire::{self, Body, DeviceRegistration},
};
use anyhow::{Context, Result, anyhow, ensure};
use std::{collections::BTreeMap, path::Path, time::Duration};

pub type Enrollment = BTreeMap<String, String>;
pub async fn connect(url: &str, store: &IdentityStore) -> Result<async_nats::Client> {
    let key = store.nkey()?;
    let result = connection_options(url, &key)?.connect(url).await;
    if url.starts_with("tls://") {
        result.context("Broker connection failed. Check hostname, CA trust, clock and access with the operator. Keep TLS enabled.")
    } else {
        Ok(result?)
    }
}
/// Includes shared TLS policy, request isolation, and finite connection deadlines.
pub fn connection_options(url: &str, key: &nkeys::KeyPair) -> Result<async_nats::ConnectOptions> {
    crate::tls::TlsConfig::from_env()?.apply(
        url,
        async_nats::ConnectOptions::with_nkey(key.seed()?)
            .custom_inbox_prefix(format!("_INBOX.{}", key.public_key()))
            .request_timeout(Some(Duration::from_secs(5)))
            .connection_timeout(Duration::from_secs(5)),
    )
}

pub async fn register(client: &async_nats::Client, registration: DeviceRegistration) -> Result<()> {
    let response = client
        .request(
            wire::REGISTER,
            wire::encode(Body::Register(registration))?.into(),
        )
        .await?;
    ensure!(
        matches!(wire::decode(&response.payload)?, Body::Registered),
        "registration rejected"
    );
    Ok(())
}
/// Validate both the returned signature/package and the requested endpoint.
pub async fn lookup(
    client: &async_nats::Client,
    user: &str,
    device: &str,
) -> Result<DeviceRegistration> {
    wire::validate_id(user)?;
    wire::validate_id(device)?;
    let response = client
        .request(
            wire::LOOKUP,
            wire::encode(Body::Lookup {
                user: user.into(),
                device: device.into(),
            })?
            .into(),
        )
        .await?;
    let Body::Found(registration) = wire::decode(&response.payload)? else {
        anyhow::bail!("device not found or lookup rejected");
    };
    verify(&registration)?;
    ensure!(
        registration.payload.user_id == user && registration.payload.device_id == device,
        "directory returned a different device"
    );
    Ok(registration)
}
pub async fn find(
    store: &async_nats::jetstream::kv::Store,
    enrollment: &Enrollment,
    user: &str,
    device: &str,
) -> Result<Body> {
    wire::validate_id(user)?;
    wire::validate_id(device)?;
    let key = format!("users.{user}.devices.{device}");
    let Some(bytes) = store.get(&key).await? else {
        return Ok(Body::NotFound);
    };
    let Body::Register(registration) = wire::decode(&bytes)? else {
        anyhow::bail!("invalid directory record");
    };
    verify(&registration)?;
    ensure!(
        registration.payload.key() == key
            && enrollment.get(&key) == Some(&registration.payload.nats_public_key),
        "directory enrollment mismatch"
    );
    Ok(Body::Found(registration))
}
/// Look up established production buckets. Errors never trigger creation.
pub async fn lookup_resources(
    client: async_nats::Client,
) -> Result<async_nats::jetstream::kv::Store> {
    let js = async_nats::jetstream::new(client);
    js.get_key_value("CHANNELS").await?;
    Ok(js.get_key_value("IDENTITIES").await?)
}

pub async fn provision(client: async_nats::Client) -> Result<async_nats::jetstream::kv::Store> {
    let js = async_nats::jetstream::new(client);
    for (name, subjects) in [
        (
            "CHAT",
            vec![
                "epochgrid.v1.group.*.message",
                "epochgrid.v1.group.*.handshake",
            ],
        ),
        ("MAILBOX", vec!["epochgrid.v1.user.*.*.inbox"]),
    ] {
        js.get_or_create_stream(async_nats::jetstream::stream::Config {
            name: name.into(),
            subjects: subjects.into_iter().map(str::to_owned).collect(),
            max_message_size: wire::MAX_WIRE as i32,
            ..Default::default()
        })
        .await?;
    }
    let mut identities = None;
    for bucket in ["IDENTITIES", "CHANNELS"] {
        let store = match js.get_key_value(bucket).await {
            Ok(store) => store,
            Err(_) => {
                js.create_key_value(async_nats::jetstream::kv::Config {
                    bucket: bucket.into(),
                    history: 1,
                    ..Default::default()
                })
                .await?
            }
        };
        if bucket == "IDENTITIES" {
            identities = Some(store);
        }
    }
    identities.ok_or_else(|| anyhow!("IDENTITIES not provisioned"))
}
pub async fn accept(
    store: &async_nats::jetstream::kv::Store,
    enrollment: &Enrollment,
    registration: DeviceRegistration,
) -> Result<()> {
    verify(&registration)?;
    project_registration(store, enrollment, registration).await
}
/// Repair only a registration already authenticated in the persisted log.
/// Historical package expiry must not prevent service restart.
pub(crate) async fn project_registration(
    store: &async_nats::jetstream::kv::Store,
    enrollment: &Enrollment,
    registration: DeviceRegistration,
) -> Result<()> {
    crate::identity::verify_signature(&registration)?;
    let key = registration.payload.key();
    ensure!(
        enrollment.get(&key) == Some(&registration.payload.nats_public_key),
        "device is not enrolled"
    );
    let bytes = wire::encode(Body::Register(registration))?;
    match store.create(&key, bytes.clone().into()).await {
        Ok(_) => Ok(()),
        Err(error) => {
            // Exact retries are safe; never overwrite another binding or an existing KeyPackage.
            let existing = store.get(&key).await?;
            ensure!(
                existing.as_deref() == Some(bytes.as_slice()),
                "registration conflict: {error}"
            );
            Ok(())
        }
    }
}
/// Generate public server configuration and enrollment from pre-created local devices.
pub fn dev_config(root: &Path, port: u16) -> Result<()> {
    dev_config_with_enrollment(root, port, &[])
}

/// Operator-provided PUBLIC bindings; no private installation state is imported.
pub fn dev_config_with_enrollment(root: &Path, port: u16, additions: &[String]) -> Result<()> {
    let mut all = Enrollment::new();
    for user in ["alice", "bob", "service"] {
        let mut store = IdentityStore::open(&root.join(user))?;
        let registration = match store.registration() {
            Ok(r) => r,
            Err(_) => store.init(user, "laptop")?,
        };
        all.insert(
            registration.payload.key(),
            registration.payload.nats_public_key,
        );
    }
    let path = root.join("additional-enrollment.json");
    let mut extra: Enrollment = match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice(&bytes)?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Enrollment::new(),
        Err(error) => return Err(error.into()),
    };
    for addition in additions {
        let (endpoint, key) = addition
            .split_once('=')
            .ok_or_else(|| anyhow!("use USER/DEVICE=NKEY"))?;
        let (user, device) = endpoint
            .split_once('/')
            .ok_or_else(|| anyhow!("use USER/DEVICE=NKEY"))?;
        wire::validate_id(user)?;
        wire::validate_id(device)?;
        let endpoint = format!("users.{user}.devices.{device}");
        ensure!(
            extra.get(&endpoint).is_none_or(|old| old == key),
            "enrollment replacement requires a future revocation workflow"
        );
        extra.insert(endpoint, key.into());
    }
    for (endpoint, key) in &extra {
        let parts: Vec<_> = endpoint.split('.').collect();
        ensure!(
            parts.len() == 4 && parts[0] == "users" && parts[2] == "devices",
            "invalid enrollment endpoint"
        );
        wire::validate_id(parts[1])?;
        wire::validate_id(parts[3])?;
        ensure!(
            parts[1] != "service" && parts[1] != "system" && !all.contains_key(endpoint),
            "reserved enrollment endpoint"
        );
        ensure!(key.starts_with('U'), "user NKey required");
        nkeys::KeyPair::from_public_key(key)?;
        all.insert(endpoint.clone(), key.clone());
    }
    ensure!(
        all.values()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            == all.len(),
        "each device needs an independent NKey"
    );
    let mut enrollment = all.clone();
    enrollment.remove("users.service.devices.laptop");
    let mut system = IdentityStore::open(&root.join("system"))?;
    let system_key = match system.registration() {
        Ok(registration) => registration.payload.nats_public_key,
        Err(_) => system.init("system", "operator")?.payload.nats_public_key,
    };
    let revoked: std::collections::BTreeSet<String> =
        match std::fs::read(root.join("revoked-nkeys.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Default::default(),
            Err(error) => return Err(error.into()),
        };
    std::fs::create_dir_all(root.join("auth"))?;
    std::fs::write(root.join("auth/users.conf"), render_users(&all, &revoked))?;
    std::fs::write(
        root.join("public-enrollment.json"),
        serde_json::to_vec_pretty(&all)?,
    )?;
    std::fs::write(path, serde_json::to_vec_pretty(&extra)?)?;
    std::fs::write(
        root.join("enrollment.json"),
        serde_json::to_vec_pretty(&enrollment)?,
    )?;
    std::fs::write(
        root.join("nats.conf"),
        format!(
            "listen: 127.0.0.1:{port}\nmax_payload: 65536\njetstream {{store_dir: \"{}\"}}\nsystem_account: EG_SYS\naccounts {{ EG_SYS {{ users: [{{nkey: \"{system_key}\", permissions: {{publish: [\"$SYS.REQ.SERVER.*.RELOAD\"], subscribe: [\"_INBOX.{system_key}.>\"]}}}}] }} }}\nauthorization {{ include \"{}\" }}\n",
            root.canonicalize()?.join("jetstream").display(),
            "auth/users.conf"
        ),
    )?;
    // Container path and listener differ; host port is bound to loopback by Compose.
    let host = std::fs::read_to_string(root.join("nats.conf"))?;
    std::fs::write(
        root.join("nats-compose.conf"),
        host.replace(&format!("127.0.0.1:{port}"), "0.0.0.0:4222")
            .replace(
                &root.canonicalize()?.join("jetstream").display().to_string(),
                "/data",
            ),
    )?;
    Ok(())
}

/// Initial KeyPackages are single-use. Retrying the same group's claim is idempotent.
pub async fn claim(
    store: &async_nats::jetstream::kv::Store,
    enrollment: &Enrollment,
    user: &str,
    device: &str,
    group: &str,
) -> Result<Body> {
    wire::validate_id(group)?;
    let found = find(store, enrollment, user, device).await?;
    ensure!(matches!(found, Body::Found(_)), "device not found");
    let key = format!("claims.{user}.{device}");
    if store.create(&key, group.to_owned().into()).await.is_err() {
        ensure!(
            store.get(&key).await?.as_deref() == Some(group.as_bytes()),
            "KeyPackage already reserved for another group"
        );
    }
    Ok(found)
}
pub async fn claim_keypackage(
    client: &async_nats::Client,
    user: &str,
    device: &str,
    group: &str,
) -> Result<DeviceRegistration> {
    wire::validate_id(user)?;
    wire::validate_id(device)?;
    wire::validate_id(group)?;
    let response = request_idempotent(
        client,
        wire::KEYPACKAGE,
        Body::ClaimKeyPackage {
            user: user.into(),
            device: device.into(),
            group: group.into(),
        },
    )
    .await?;
    let Body::Found(registration) = wire::decode(&response.payload)? else {
        anyhow::bail!(
            "KeyPackage unavailable (one invitation per device until replenishment is implemented)"
        );
    };
    verify(&registration)?;
    ensure!(
        registration.payload.user_id == user && registration.payload.device_id == device,
        "directory endpoint mismatch"
    );
    Ok(registration)
}
pub async fn provision_mailboxes(
    client: async_nats::Client,
    enrollment: &Enrollment,
) -> Result<()> {
    let js = async_nats::jetstream::new(client);
    let stream = js.get_stream("MAILBOX").await?;
    for (endpoint, key) in enrollment {
        let parts: Vec<_> = endpoint.split('.').collect();
        ensure!(
            parts.len() == 4 && parts[0] == "users" && parts[2] == "devices",
            "invalid enrollment endpoint"
        );
        wire::validate_id(parts[1])?;
        wire::validate_id(parts[3])?;
        nkeys::KeyPair::from_public_key(key)?;
        let consumer = stream
            .get_or_create_consumer(
                &format!("device_{key}"),
                async_nats::jetstream::consumer::pull::Config {
                    durable_name: Some(format!("device_{key}")),
                    filter_subject: format!("epochgrid.v1.user.{}.{}.inbox", parts[1], parts[3]),
                    ack_policy: async_nats::jetstream::consumer::AckPolicy::Explicit,
                    ack_wait: Duration::from_secs(5),
                    max_ack_pending: 1,
                    max_batch: 1,
                    ..Default::default()
                },
            )
            .await?;
        let config = &consumer.cached_info().config;
        ensure!(
            config.filter_subject == format!("epochgrid.v1.user.{}.{}.inbox", parts[1], parts[3])
                && config.filter_subjects.is_empty()
                && config.max_ack_pending == 1
                && config.max_batch == 1
                && config.deliver_subject.is_none()
                && config.ack_policy == async_nats::jetstream::consumer::AckPolicy::Explicit,
            "MAILBOX consumer has unsafe configuration; admission remains closed"
        );
    }
    Ok(())
}

/// One durable consumer per device in the existing shared development namespace.
/// Only the service can create consumers; clients cannot alter filters or progress.
pub async fn provision_chat_consumers(
    client: async_nats::Client,
    enrollment: &Enrollment,
) -> Result<()> {
    let stream = async_nats::jetstream::new(client)
        .get_stream("CHAT")
        .await?;
    for key in enrollment.values() {
        stream
            .create_consumer(async_nats::jetstream::consumer::pull::Config {
                durable_name: Some(format!("device_{key}")),
                filter_subject: "epochgrid.v1.group.*.*".into(),
                deliver_policy: async_nats::jetstream::consumer::DeliverPolicy::All,
                ack_policy: async_nats::jetstream::consumer::AckPolicy::Explicit,
                ack_wait: Duration::from_secs(2),
                max_ack_pending: 1,
                max_batch: 1,
                ..Default::default()
            })
            .await?;
    }
    Ok(())
}

pub(crate) fn render_users(
    all: &Enrollment,
    revoked: &std::collections::BTreeSet<String>,
) -> String {
    // Reload clears dynamic response grants. Keep replies restricted to active
    // enrolled device inbox prefixes so the enforcement acknowledgment survives.
    let replies = all
        .values()
        .filter(|key| !revoked.contains(*key))
        .map(|key| format!("\"_INBOX.{key}.>\""))
        .collect::<Vec<_>>()
        .join(", ");
    let mut entries = Vec::new();
    for (endpoint, key) in all {
        if revoked.contains(key) {
            continue;
        }
        let inbox = format!("_INBOX.{}.>", key);
        let permissions = if endpoint == "users.service.devices.laptop" {
            format!(
                r#"publish: [{replies}, "epochgrid.v1.identity.audit", "epochgrid.v1.identity.revocations", "epochgrid.v1.identity.revoke", "$JS.API.>", "$KV.IDENTITIES.>", "$KV.CHANNELS.>", "$KV.TRANSPARENCY.>"]
subscribe: ["{inbox}", "epochgrid.v1.identity.*"]
allow_responses: {{max: 1, expires: "5s"}}"#
            )
        } else {
            format!(
                r#"publish: ["epochgrid.v1.identity.register", "epochgrid.v1.identity.lookup", "epochgrid.v1.identity.keypackage", "epochgrid.v1.identity.devices", "epochgrid.v1.identity.audit", "epochgrid.v1.identity.revoke", "epochgrid.v1.identity.revocations", "epochgrid.v1.group.*.handshake", "epochgrid.v1.group.*.message",
                    "epochgrid.v1.group.*.ephemeral", "epochgrid.v1.user.*.*.inbox", "$O.ATTACHMENTS.C.*", "$O.ATTACHMENTS.M.*", "$JS.API.STREAM.INFO.OBJ_ATTACHMENTS", "$JS.API.STREAM.MSG.GET.OBJ_ATTACHMENTS", "$JS.API.CONSUMER.INFO.MAILBOX.device_{key}", "$JS.API.CONSUMER.MSG.NEXT.MAILBOX.device_{key}", "$JS.ACK.MAILBOX.device_{key}.>", "$JS.API.CONSUMER.INFO.CHAT.device_{key}", "$JS.API.CONSUMER.MSG.NEXT.CHAT.device_{key}", "$JS.ACK.CHAT.device_{key}.>"]
subscribe: ["{inbox}", "epochgrid.v1.group.*.message", "epochgrid.v1.group.*.ephemeral"]"#,
                key = key
            )
        };
        entries.push(format!(
            "{{nkey: \"{}\", permissions: {{{permissions}}}}}",
            key
        ));
    }
    format!("users: [{}]\n", entries.join(",\n"))
}

/// Wait for a newly admitted connection before using changed subject permissions.
/// async-nats flush only drains the writer; it is not a reconnect acknowledgment.
pub async fn refresh_authorization(client: &async_nats::Client) -> Result<()> {
    use std::sync::atomic::Ordering;
    let stats = client.statistics();
    let before = stats.connects.load(Ordering::Relaxed);
    client.force_reconnect().await?;
    tokio::time::timeout(Duration::from_secs(5), async {
        while stats.connects.load(Ordering::Relaxed) <= before {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        client.flush().await
    })
    .await??;
    Ok(())
}

/// A response tied to the old inbox can disappear at lease expiry. Observe a
/// successful admission while the first request is still pending, before the
/// shorter TUI deadline cancels it. Never discard a ready rejection or success.
/// Only read-only or explicitly idempotent operations may use this helper.
async fn first_reply<T>(
    request: impl Future<Output = T>,
    admission: impl Fn() -> u64,
) -> Option<T> {
    let before = admission();
    tokio::select! {
        biased;
        reply = request => Some(reply),
        _ = async {
            while admission() == before {
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        } => None,
    }
}

// After durable staging, only repeat the same explicit JetStream ACK. A
// reconnect can orphan the first confirmation inbox. Never apply the local
// mutation twice or treat a lost confirmation as an acknowledged delivery.
pub(crate) async fn confirm_staged(
    client: &async_nats::Client,
    message: &async_nats::jetstream::Message,
) -> Result<()> {
    let stats = client.statistics();
    confirm_after_admission(
        || message.double_ack(),
        || stats.connects.load(std::sync::atomic::Ordering::Relaxed),
    )
    .await
    .map_err(|e| anyhow::anyhow!("{e}"))
}

async fn confirm_after_admission<F, Fut, E>(
    mut ack: F,
    admission: impl Fn() -> u64,
) -> std::result::Result<(), E>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = std::result::Result<(), E>>,
{
    match first_reply(ack(), admission).await {
        Some(result) => result,
        None => ack().await,
    }
}

/// Recover once on a new connection, or explicitly renew after a timeout.
pub async fn request_idempotent(
    client: &async_nats::Client,
    subject: &str,
    body: Body,
) -> Result<async_nats::Message> {
    let payload = wire::encode(body)?;
    let stats = client.statistics();
    let request = client.request(subject.to_owned(), payload.clone().into());
    match first_reply(request, || {
        stats.connects.load(std::sync::atomic::Ordering::Relaxed)
    })
    .await
    {
        Some(Ok(message)) => return Ok(message),
        Some(Err(error)) if error.kind() == async_nats::RequestErrorKind::TimedOut => {
            refresh_authorization(client).await?;
        }
        Some(Err(error)) => return Err(error.into()),
        None => {}
    }
    Ok(client.request(subject.to_owned(), payload.into()).await?)
}

/// Consumer INFO is read-only. A lease expiry may discard its response; renew
/// admission and retry once, without retrying authorization/configuration errors.
pub(crate) async fn device_consumer(
    store: &IdentityStore,
    client: &async_nats::Client,
    stream: &str,
) -> Result<async_nats::jetstream::consumer::PullConsumer> {
    let js = async_nats::jetstream::new(client.clone());
    let name = format!("device_{}", store.nkey()?.public_key());
    let stats = client.statistics();
    tokio::time::timeout(
        Duration::from_secs(15),
        consumer_read_retry(
            || js.get_consumer_from_stream(name.clone(), stream),
            || refresh_authorization(client),
            || stats.connects.load(std::sync::atomic::Ordering::Relaxed),
        ),
    )
    .await
    .context("device consumer lookup deadline exceeded")?
    .with_context(|| format!("{stream} device consumer lookup failed"))
}

async fn consumer_read_retry<T, F, Fut, R, Renew>(
    mut read: F,
    renew: R,
    admission: impl Fn() -> u64,
) -> Result<T>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<
            Output = std::result::Result<T, async_nats::jetstream::stream::ConsumerError>,
        >,
    R: FnOnce() -> Renew,
    Renew: std::future::Future<Output = Result<()>>,
{
    use async_nats::jetstream::stream::ConsumerErrorKind;
    match first_reply(read(), admission).await {
        Some(Ok(value)) => Ok(value),
        None => Ok(read().await?),
        Some(Err(error)) if error.kind() == ConsumerErrorKind::TimedOut => {
            renew()
                .await
                .context("renew authorization for consumer lookup")?;
            Ok(read().await?)
        }
        Some(Err(error)) => Err(error.into()),
    }
}

#[cfg(test)]
mod consumer_retry_tests {
    use super::*;
    use async_nats::jetstream::stream::{ConsumerError, ConsumerErrorKind};
    use std::cell::Cell;

    #[tokio::test]
    async fn staged_ack_completes_once_with_or_without_reconnect() {
        for reconnect in [false, true] {
            let calls = Cell::new(0);
            let generation = Cell::new(1);
            let confirmation = confirm_after_admission(
                || async {
                    calls.set(calls.get() + 1);
                    if reconnect && calls.get() == 1 {
                        generation.set(2);
                        std::future::pending::<()>().await;
                    }
                    Ok::<(), ()>(())
                },
                || generation.get(),
            );
            assert_eq!(
                tokio::time::timeout(Duration::from_secs(1), confirmation)
                    .await
                    .unwrap(),
                Ok(())
            );
            assert_eq!(calls.get(), if reconnect { 2 } else { 1 });
        }
    }

    #[tokio::test]
    async fn staged_ack_replays_only_pending_confirmation_once() {
        let generation = Cell::new(1);
        let calls = Cell::new(0);
        let result = confirm_after_admission(
            || async {
                calls.set(calls.get() + 1);
                generation.set(generation.get() + 1);
                if calls.get() == 1 {
                    std::future::pending::<()>().await;
                }
                Err("confirmation lost")
            },
            || generation.get(),
        )
        .await;
        assert_eq!((calls.get(), result), (2, Err("confirmation lost")));
        calls.set(0);
        let result = confirm_after_admission(
            || async {
                calls.set(calls.get() + 1);
                generation.set(generation.get() + 1);
                Err("denied")
            },
            || generation.get(),
        )
        .await;
        assert_eq!((calls.get(), result), (1, Err("denied")));
    }

    #[tokio::test]
    async fn new_admission_recovers_pending_info_inside_send_deadline() -> Result<()> {
        let generation = Cell::new(1);
        let calls = Cell::new(0);
        let value = tokio::time::timeout(
            Duration::from_secs(3),
            consumer_read_retry(
                || async {
                    calls.set(calls.get() + 1);
                    if calls.get() == 1 {
                        generation.set(2);
                        std::future::pending::<()>().await;
                    }
                    Ok(42)
                },
                || async { panic!("already readmitted") },
                || generation.get(),
            ),
        )
        .await??;
        assert_eq!((value, calls.get()), (42, 2));
        Ok(())
    }

    #[tokio::test]
    async fn ready_rejection_wins_over_concurrent_admission() {
        let generation = Cell::new(1);
        let result = first_reply(
            async {
                generation.set(2);
                Err::<(), _>("denied")
            },
            || generation.get(),
        )
        .await;
        assert_eq!(result, Some(Err("denied")));
    }

    #[tokio::test]
    async fn lost_consumer_response_recovers_once() -> Result<()> {
        let calls = Cell::new(0);
        let renewals = Cell::new(0);
        let value = consumer_read_retry(
            || {
                calls.set(calls.get() + 1);
                std::future::ready(if calls.get() == 1 {
                    Err(ConsumerError::from(ConsumerErrorKind::TimedOut))
                } else {
                    Ok(42)
                })
            },
            || {
                renewals.set(renewals.get() + 1);
                std::future::ready(Ok(()))
            },
            || 1,
        )
        .await?;
        assert_eq!((value, calls.get(), renewals.get()), (42, 2, 1));
        Ok(())
    }

    #[tokio::test]
    async fn persistent_timeout_is_bounded_and_other_errors_are_not_retried() {
        for (kind, expected_calls) in [
            (ConsumerErrorKind::TimedOut, 2),
            (ConsumerErrorKind::Request, 1),
            (ConsumerErrorKind::InvalidConsumerType, 1),
        ] {
            let calls = Cell::new(0);
            let result: Result<()> = consumer_read_retry(
                || {
                    calls.set(calls.get() + 1);
                    std::future::ready(Err(ConsumerError::from(kind.clone())))
                },
                || std::future::ready(Ok(())),
                || 1,
            )
            .await;
            assert!(result.is_err());
            assert_eq!(calls.get(), expected_calls);
        }
    }

    #[tokio::test]
    async fn failed_readmission_does_not_retry_consumer_read() {
        let calls = Cell::new(0);
        let result: Result<()> = consumer_read_retry(
            || {
                calls.set(calls.get() + 1);
                std::future::ready(Err(ConsumerError::from(ConsumerErrorKind::TimedOut)))
            },
            || std::future::ready(Err(anyhow::anyhow!("admission denied"))),
            || 1,
        )
        .await;
        assert!(format!("{:#}", result.unwrap_err()).contains("admission denied"));
        assert_eq!(calls.get(), 1);
    }
}

#[cfg(test)]
mod enrollment_tests {
    use super::*;

    #[test]
    fn public_enrollment_preserves_bindings_and_rejects_aliases() -> Result<()> {
        let root = tempfile::tempdir()?;
        dev_config(root.path(), 4222)?;
        let first = nkeys::KeyPair::new_user();
        let second = nkeys::KeyPair::new_user();
        let binding = format!("alice/desktop={}", first.public_key());
        dev_config_with_enrollment(root.path(), 4222, &[binding])?;
        let public_file = root.path().join("additional-enrollment.json");
        let original = std::fs::read(&public_file)?;
        dev_config(root.path(), 4222)?;
        assert_eq!(std::fs::read(&public_file)?, original);
        for invalid in [
            format!("alice/desktop={}", second.public_key()),
            format!("alice/other={}", first.public_key()),
            format!("service/desktop={}", second.public_key()),
            format!("alice/laptop={}", second.public_key()),
            format!("alice/*={}", second.public_key()),
            format!("alice/other={}", first.seed()?),
        ] {
            assert!(dev_config_with_enrollment(root.path(), 4222, &[invalid]).is_err());
            assert_eq!(std::fs::read(&public_file)?, original);
        }
        for file in ["additional-enrollment.json", "enrollment.json", "nats.conf"] {
            assert!(!std::fs::read_to_string(root.path().join(file))?.contains(&first.seed()?));
        }
        Ok(())
    }
}
