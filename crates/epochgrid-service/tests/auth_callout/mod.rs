use super::{Process, mvp::cli};
use anyhow::{Context, Result, ensure};
use epochgrid_core::{identity::IdentityStore, identity_model::AuthRegistry, transport};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    net::TcpListener,
    path::Path,
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

async fn init(root: &Path) -> Result<()> {
    let mut output = tempfile::tempfile()?;
    let mut child = Process(
        Command::new(crate::service_binary())
            .arg("--home")
            .arg(root.join("backend"))
            .arg("auth-init")
            .stdout(Stdio::null())
            .stderr(output.try_clone()?)
            .spawn()?,
    );
    tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            if let Some(status) = child.0.try_wait()? {
                output.seek(SeekFrom::Start(0))?;
                let mut text = String::new();
                output.take(8192).read_to_string(&mut text)?;
                ensure!(status.success(), "auth-init failed: {text}");
                return Ok::<_, anyhow::Error>(());
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .context("auth-init timed out")?
}
fn daemon(root: &Path, url: &str) -> Result<Process> {
    let log = File::options()
        .create(true)
        .append(true)
        .open(root.join("backend.log"))?;
    Ok(Process(
        Command::new(crate::service_binary())
            .arg("--home")
            .arg(root.join("backend"))
            .arg("--server")
            .arg(url)
            .args(["serve", "--auth-config"])
            .arg(root.join("backend/auth.json"))
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?,
    ))
}
// async-nats 0.50 can return a handle on INFO before the server's
// authorization response. Only the first connection may supply evidence.
async fn require_revoked_denial(url: &str, store: &IdentityStore) -> Result<()> {
    let (tx, mut rx) = tokio::sync::mpsc::channel(1);
    let result = transport::connection_options(url, &store.nkey()?)?
        .reconnect_delay_callback(|_| Duration::from_secs(30))
        .event_callback(move |event| {
            let tx = tx.clone();
            async move {
                match event {
                    async_nats::Event::ServerError(error) => {
                        let _ = tx.try_send(matches!(
                            error,
                            async_nats::ServerError::AuthorizationViolation
                        ));
                    }
                    async_nats::Event::Disconnected | async_nats::Event::Closed => {
                        let _ = tx.try_send(false);
                    }
                    _ => {}
                }
            }
        })
        .connect(url)
        .await;
    match result {
        Err(error) => ensure!(
            error.kind() == async_nats::ConnectErrorKind::AuthorizationViolation,
            "revoked admission failed without authorization denial: {:?}",
            error.kind()
        ),
        Ok(_client) => ensure!(
            tokio::time::timeout(Duration::from_secs(8), rx.recv())
                .await
                .context("revoked device received no explicit denial")?
                == Some(true),
            "revoked connection ended without explicit authorization denial"
        ),
    }
    Ok(())
}

async fn errors_at_least(errors: &AtomicUsize, count: usize) -> Result<()> {
    tokio::time::timeout(Duration::from_secs(3), async {
        while errors.load(Ordering::SeqCst) < count {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .context("expected NATS authorization denial")?;
    Ok(())
}
#[tokio::test]
#[ignore = "TD-002: dynamic authorization instability; run scripts/dev/verify.sh nats-dynamic"]
async fn dynamic_enrollment_inbox_isolation_revocation_without_reload() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let result = tokio::time::timeout(Duration::from_secs(180), workflow(temp.path()))
        .await
        .context("dynamic auth test exceeded 180s")?;
    if result.is_err() {
        for file in ["backend.log", "nats.log"] {
            eprintln!(
                "{file}: {}",
                std::fs::read_to_string(temp.path().join(file)).unwrap_or_default()
            );
        }
    }
    result
}
// A three-second lease intentionally races request/reply. Resume is durable and
// idempotent; exercise the same finite retry behavior as the persistent client.
async fn resume(
    store: &IdentityStore,
    client: &async_nats::Client,
    name: &str,
) -> Result<epochgrid_core::history::SyncReport> {
    tokio::time::timeout(Duration::from_secs(20), async {
        let mut last = None;
        for _ in 0..3 {
            match epochgrid_core::history::resume(store, client, name).await {
                Ok(report) => return Ok(report),
                Err(error) => last = Some(error),
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        Err(last.context("resume had no attempts")?)
    })
    .await
    .context("dynamic resume exceeded 20s")?
}

async fn workflow(root: &Path) -> Result<()> {
    init(root).await?;
    let path = root.join("backend/auth.json");
    let mut config: serde_json::Value = serde_json::from_slice(&std::fs::read(&path)?)?;
    config["development_plaintext"] = true.into();
    config["authorization_ttl_seconds"] = 3.into();
    std::fs::write(&path, serde_json::to_vec(&config)?)?;
    let port = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
    let url = format!("nats://127.0.0.1:{port}");
    let config = format!(
        "listen: 127.0.0.1:{port}\nmax_payload: 65536\njetstream {{store_dir: \"{}\"}}\n{}",
        root.join("js").display(),
        std::fs::read_to_string(root.join("backend/nats-reference.conf"))?
    );
    std::fs::write(root.join("nats.conf"), &config)?;
    let log = File::create(root.join("nats.log"))?;
    let mut nats = Process(
        Command::new(std::env::var("NATS_SERVER")?)
            .arg("-c")
            .arg(root.join("nats.conf"))
            .stdout(log.try_clone()?)
            .stderr(log)
            .spawn()?,
    );
    // Authenticate the fixed callout service credential to establish actual readiness.
    let auth_config = epochgrid_core::auth_callout::Config::load(&path)?;
    let mut ready = false;
    for _ in 0..30 {
        if auth_config.connect(&url).await.is_ok() {
            ready = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    ensure!(ready, "NATS failed startup");
    let mut backend = daemon(root, &url)?;
    let mut registry = AuthRegistry::open(&root.join("backend"))?;
    for user in ["alice", "bob"] {
        let token = registry.invite(user, 60)?;
        // Initial startup may deny until the signed revocation log has been reconciled.
        let mut enrolled = false;
        for _ in 0..3 {
            if cli(
                root,
                &url,
                user,
                &["identity", "enroll"],
                Some(token.as_bytes()),
            )
            .await
            .is_ok()
            {
                enrolled = true;
                break;
            }
            ensure!(
                backend.0.try_wait()?.is_none(),
                "backend exited: {}",
                std::fs::read_to_string(root.join("backend.log"))?
            );
        }
        ensure!(enrolled, "dynamic enrollment failed");
    }
    let alice = IdentityStore::open(&root.join("alice"))?;
    let bob = IdentityStore::open(&root.join("bob"))?;
    let a = alice.registration()?.payload;
    let b = bob.registration()?.payload;
    ensure!(
        !config.contains(&a.nats_public_key) && !config.contains(&b.nats_public_key),
        "device appears in static NATS configuration"
    );
    let client = transport::connect(&url, &alice).await?;
    // Reject unsupported transfers before file access, manifest lookup or Object Store I/O.
    use epochgrid_core::attachments::{self, Limits};
    let output = root.join("excluded-attachment");
    let upload = attachments::send_file(
        &alice,
        &client,
        "missing",
        &output,
        "application/octet-stream",
        Limits::default(),
    )
    .await
    .unwrap_err();
    let download = attachments::save_file(
        &alice,
        &client,
        "missing",
        "missing",
        &output,
        Limits::default(),
    )
    .await
    .unwrap_err();
    for error in [upload, download] {
        ensure!(error.to_string() == "dynamic attachment transfers are unavailable in alpha");
    }
    ensure!(!output.exists());
    let found =
        epochgrid_core::transparency::lookup(&client, &alice, &b.user_id, &b.device_id).await?;
    ensure!(found.payload.nats_public_key == b.nats_public_key);
    // The same normal client functions used by CLI/TUI must work with no static users.
    use epochgrid_core::{delivery, history};
    let token = registry.invite("alice", 60)?;
    cli(
        root,
        &url,
        "desktop",
        &["identity", "enroll", "--device", "desktop"],
        Some(token.as_bytes()),
    )
    .await?;
    let desktop = IdentityStore::open(&root.join("desktop"))?;
    let d = desktop.registration()?.payload;
    let desktop_client = transport::connect(&url, &desktop).await?;
    let bob_chat = transport::connect(&url, &bob).await?;
    alice.create_group("engineering")?;
    delivery::invite(&alice, &client, "engineering", &b.user_id, &b.device_id)
        .await
        .context("invite bob")?;
    delivery::join_next(&bob, &bob_chat, &a.user_id, &a.device_id)
        .await
        .context("join bob")?;
    delivery::invite(&alice, &client, "engineering", &d.user_id, &d.device_id)
        .await
        .context("invite desktop")?;
    delivery::join_next(&desktop, &desktop_client, &a.user_id, &a.device_id)
        .await
        .context("join desktop")?;
    resume(&bob, &bob_chat, "engineering").await?;
    let secret = b"EPOCHGRID_DYNAMIC_SECRET_91F3";
    let encrypted = alice.encrypt_message("engineering", secret)?;
    delivery::flush_outbox(&alice, &client).await?;
    for (store, connection) in [(&bob, &bob_chat), (&desktop, &desktop_client)] {
        resume(store, connection, "engineering").await?;
        ensure!(
            store
                .history("engineering", 20, None)?
                .iter()
                .any(|m| m.plaintext.as_deref() == Some(secret))
        );
    }
    ensure!(!encrypted.windows(secret.len()).any(|w| w == secret));
    bob.encrypt_message("engineering", b"dynamic reply")?;
    delivery::flush_outbox(&bob, &bob_chat).await?;
    resume(&alice, &client, "engineering").await?;
    ensure!(
        alice
            .history("engineering", 20, None)?
            .iter()
            .any(|m| m.plaintext.as_deref() == Some(b"dynamic reply"))
    );
    // A device remains admitted while losing access to a single group.
    alice.remove_member("engineering", &d.user_id, &d.device_id)?;
    delivery::flush_outbox(&alice, &client).await?;
    resume(&bob, &bob_chat, "engineering").await?;
    ensure!(registry.authorized_groups(&d.nats_public_key)?.is_empty());
    let future = alice.encrypt_message("engineering", b"after member removal")?;
    ensure!(desktop.decrypt_message("engineering", &future).is_err());
    delivery::flush_outbox(&alice, &client).await?;
    resume(&bob, &bob_chat, "engineering").await?;
    let consumer = history::consumer(&desktop, &desktop_client).await?;
    ensure!(consumer.cached_info().config.filter_subjects == ["epochgrid.v1.group._none_.message"]);
    // Keep two active leaves after revocation so post-rekey messaging is exercised.
    let token = registry.invite("alice", 60)?;
    cli(
        root,
        &url,
        "phone",
        &["identity", "enroll", "--device", "phone"],
        Some(token.as_bytes()),
    )
    .await?;
    let phone = IdentityStore::open(&root.join("phone"))?;
    let p = phone.registration()?.payload;
    let phone_client = transport::connect(&url, &phone).await?;
    delivery::invite(&alice, &client, "engineering", &p.user_id, &p.device_id)
        .await
        .context("invite phone")?;
    delivery::join_next(&phone, &phone_client, &a.user_id, &a.device_id)
        .await
        .context("join phone")?;
    resume(&bob, &bob_chat, "engineering").await?;
    let mut unknown = IdentityStore::open(&root.join("unknown"))?;
    unknown.init(&a.user_id, "unknown")?;
    ensure!(
        transport::connect(&url, &unknown).await.is_err(),
        "unregistered device admitted"
    );
    // Exercise the signed policy endpoint: devices never obtain policy-write authority
    // merely by being admitted to the NATS account.
    use epochgrid_core::{
        authorization::{Member, PolicyUpdate, SUBJECT},
        wire::{self, Body},
    };
    use futures_util::StreamExt;
    let gid = "a".repeat(32);
    let policy = PolicyUpdate {
        version: 1,
        gid: gid.clone(),
        expected_generation: 0,
        epoch: 0,
        signer: a.nats_public_key.clone(),
        members: vec![Member {
            nkey: a.nats_public_key.clone(),
            leaf: 0,
        }],
    }
    .sign(&alice.nkey()?)?;
    let reply = transport::request_idempotent(&client, SUBJECT, Body::GroupPolicy(policy.clone()))
        .await
        .context("create group policy")?;
    ensure!(matches!(
        wire::decode(&reply.payload)?,
        Body::PolicyApplied { generation: 1 }
    ));
    let bob_client = transport::connect(&url, &bob).await?;
    let mut takeover = policy.update.clone();
    takeover.signer = b.nats_public_key.clone();
    takeover.expected_generation = 1;
    takeover.epoch = 1;
    takeover.members.push(Member {
        nkey: b.nats_public_key.clone(),
        leaf: 1,
    });
    let reply = transport::request_idempotent(
        &bob_client,
        SUBJECT,
        Body::GroupPolicy(takeover.sign(&bob.nkey()?)?),
    )
    .await
    .context("submit unauthorized takeover")?;
    ensure!(matches!(wire::decode(&reply.payload)?, Body::Rejected));
    let group_client = transport::connect(&url, &alice).await?;
    let allowed = format!("epochgrid.v1.group.{gid}.ephemeral");
    let mut events = group_client.subscribe(allowed.clone()).await?;
    group_client.flush().await?;
    group_client.publish(allowed, vec![0_u8; 32].into()).await?;
    ensure!(
        tokio::time::timeout(Duration::from_secs(2), events.next())
            .await?
            .is_some(),
        "authorized group traffic missing"
    );
    // Issue Bob a group grant, then remove it without revoking his whole device.
    let mut shared = policy.update.clone();
    shared.expected_generation = 1;
    shared.epoch = 1;
    shared.members.push(Member {
        nkey: b.nats_public_key.clone(),
        leaf: 1,
    });
    let response = transport::request_idempotent(
        &client,
        SUBJECT,
        Body::GroupPolicy(shared.clone().sign(&alice.nkey()?)?),
    )
    .await
    .context("grant group membership")?;
    ensure!(matches!(
        wire::decode(&response.payload)?,
        Body::PolicyApplied { generation: 2 }
    ));
    let removed_errors = Arc::new(AtomicUsize::new(0));
    let observed_removal = removed_errors.clone();
    let member_client = async_nats::ConnectOptions::with_nkey(bob.nkey()?.seed()?)
        .custom_inbox_prefix(format!("_INBOX.{}", b.nats_public_key))
        .event_callback(move |event| {
            let errors = observed_removal.clone();
            async move {
                if matches!(event, async_nats::Event::ServerError(async_nats::ServerError::Other(ref message)) if message.to_ascii_lowercase().contains("permissions violation")) {
                    errors.fetch_add(1, Ordering::SeqCst);
                }
            }
        })
        .connect(&url)
        .await?;
    let subject = format!("epochgrid.v1.group.{gid}.ephemeral");
    let mut membership = member_client.subscribe(subject.clone()).await?;
    member_client.flush().await?;
    member_client
        .publish(subject.clone(), vec![0_u8; 32].into())
        .await?;
    ensure!(
        tokio::time::timeout(Duration::from_secs(2), membership.next())
            .await?
            .is_some()
    );
    shared.expected_generation = 2;
    shared.epoch = 2;
    shared.members.pop();
    let response = transport::request_idempotent(
        &client,
        SUBJECT,
        Body::GroupPolicy(shared.sign(&alice.nkey()?)?),
    )
    .await
    .context("remove group membership")?;
    ensure!(matches!(
        wire::decode(&response.payload)?,
        Body::PolicyApplied { generation: 3 }
    ));
    // Lease expiry causes a fresh callout and the existing subscription is denied.
    tokio::time::timeout(Duration::from_secs(6), async {
        while removed_errors.load(Ordering::SeqCst) < 1 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .context("removed group subscription survived lease renewal")?;
    member_client
        .publish(subject, vec![0_u8; 32].into())
        .await?;
    member_client.flush().await?;
    errors_at_least(&removed_errors, 2).await?;
    let removed = transport::connect(&url, &bob).await?;
    ensure!(
        !registry
            .authorized_groups(&b.nats_public_key)?
            .contains(&gid)
    );
    drop(removed);
    let errors = Arc::new(AtomicUsize::new(0));
    let observed = errors.clone();
    let scoped = async_nats::ConnectOptions::with_nkey(alice.nkey()?.seed()?)
        .custom_inbox_prefix(format!("_INBOX.{}", a.nats_public_key))
        .event_callback(move |event| {
            let errors = observed.clone();
            async move {
                if matches!(event, async_nats::Event::ServerError(async_nats::ServerError::Other(ref message)) if message.to_ascii_lowercase().contains("permissions violation")) {
                    errors.fetch_add(1, Ordering::SeqCst);
                }
            }
        })
        .connect(&url)
        .await?;
    let bob_inbox = format!("epochgrid.v1.user.{}.{}.inbox", b.user_id, b.device_id);
    let _forbidden = scoped.subscribe(bob_inbox.clone()).await?;
    scoped.flush().await?;
    errors_at_least(&errors, 1).await?;
    scoped
        .publish(bob_inbox.clone(), "forbidden".into())
        .await?;
    scoped.flush().await?;
    errors_at_least(&errors, 2).await?;
    let unrelated = format!("epochgrid.v1.group.{}.message", "b".repeat(32));
    let _other = scoped.subscribe(unrelated.clone()).await?;
    scoped.flush().await?;
    errors_at_least(&errors, 3).await?;
    scoped.publish(unrelated, vec![0_u8; 32].into()).await?;
    scoped.flush().await?;
    errors_at_least(&errors, 4).await?;

    for (index, subject) in [
        format!(
            "$JS.API.CONSUMER.MSG.NEXT.CHAT.device_{}",
            b.nats_public_key
        ),
        format!(
            "$JS.API.CONSUMER.MSG.NEXT.MAILBOX.device_{}",
            b.nats_public_key
        ),
        "$JS.API.STREAM.MSG.GET.CHAT".into(),
        "$JS.API.CONSUMER.CREATE.CHAT.forbidden".into(),
    ]
    .into_iter()
    .enumerate()
    {
        scoped.publish(subject, "{}".into()).await?;
        scoped.flush().await?;
        errors_at_least(&errors, index + 5).await?;
    }

    let disconnected = Arc::new(AtomicUsize::new(0));
    let watch = disconnected.clone();
    let bob_live = async_nats::ConnectOptions::with_nkey(bob.nkey()?.seed()?)
        .custom_inbox_prefix(format!("_INBOX.{}", b.nats_public_key))
        .event_callback(move |event| {
            let watch = watch.clone();
            async move {
                if matches!(event, async_nats::Event::Disconnected) {
                    watch.fetch_add(1, Ordering::SeqCst);
                }
            }
        })
        .connect(&url)
        .await?;
    let _own = bob_live.subscribe(bob_inbox).await?;
    bob_live.flush().await?;
    let control = IdentityStore::open(&root.join("backend/control"))?;
    let admin = transport::connect(&url, &control).await?;
    epochgrid_core::revocation::revoke(&admin, &control, &b.user_id, &b.device_id)
        .await
        .context("revoke bob")?;
    require_revoked_denial(&url, &bob)
        .await
        .context("after revocation")?;
    tokio::time::timeout(Duration::from_secs(5), async {
        while disconnected.load(Ordering::SeqCst) == 0 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .context("existing revoked connection did not expire")?;
    let before = alice.group_epoch("engineering")?;
    resume(&alice, &client, "engineering").await?;
    ensure!(
        alice.group_epoch("engineering")? == before + 1,
        "revocation did not advance MLS epoch"
    );
    ensure!(alice.members("engineering")?.len() == 2);
    let revoked_future = alice.encrypt_message("engineering", b"after device revocation")?;
    ensure!(bob.decrypt_message("engineering", &revoked_future).is_err());
    delivery::flush_outbox(&alice, &client).await?;
    let policy = registry
        .policy_state(&alice.group("engineering")?.gid)?
        .context("missing converged policy")?;
    ensure!(policy.epoch == alice.group_epoch("engineering")? && policy.members.len() == 2);
    resume(&phone, &phone_client, "engineering").await?;
    ensure!(
        phone
            .history("engineering", 20, None)?
            .iter()
            .any(|m| m.plaintext.as_deref() == Some(b"after device revocation"))
    );
    drop(phone);
    drop(phone_client);
    let phone = IdentityStore::open(&root.join("phone"))?;
    let phone_client = transport::connect(&url, &phone).await?;
    phone.encrypt_message("engineering", b"restart after revocation")?;
    delivery::flush_outbox(&phone, &phone_client).await?;
    resume(&alice, &client, "engineering").await?;
    ensure!(
        alice
            .history("engineering", 20, None)?
            .iter()
            .any(|m| m.plaintext.as_deref() == Some(b"restart after revocation"))
    );
    // Inspect the actual stream representation, not only local encryption output.
    let mut stream = async_nats::jetstream::new(admin.clone())
        .get_stream("CHAT")
        .await?;
    let last = stream.info().await?.state.last_sequence;
    for sequence in 1..=last {
        let stored = stream.get_raw_message(sequence).await?;
        ensure!(!stored.payload.windows(secret.len()).any(|w| w == secret));
    }
    ensure!(std::fs::read_to_string(root.join("nats.conf"))? == config);
    ensure!(
        !root.join("backend/auth/users.conf").exists()
            && !root.join("backend/revoked-nkeys.json").exists()
    );
    ensure!(nats.0.try_wait()?.is_none());
    ensure!(
        !std::fs::read_to_string(root.join("nats.log"))?
            .to_ascii_lowercase()
            .contains("reload")
    );
    drop(control);
    drop(admin);
    drop(backend);
    backend = daemon(root, &url)?;
    // A revoked identity remains denied while the service replays durable state.
    require_revoked_denial(&url, &bob)
        .await
        .context("after restart")?;
    ensure!(
        backend.0.try_wait()?.is_none(),
        "backend restart failed: {}",
        std::fs::read_to_string(root.join("backend.log"))?
    );
    ensure!(transport::connect(&url, &alice).await.is_ok());
    ensure!(std::fs::read_to_string(root.join("nats.conf"))? == config);
    Ok(())
}
