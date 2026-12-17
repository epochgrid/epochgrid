//! Real production-profile binaries, isolated CA material and operator-owned NATS.
use super::Process;
use anyhow::{Context, Result, ensure};
use epochgrid_core::{identity::IdentityStore, identity_model::AuthRegistry, tls::TlsConfig};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    net::TcpListener,
    path::Path,
    process::{Command, Output},
    time::Duration,
};

fn production(command: &mut Command, ca: Option<&Path>, first: bool) {
    command
        .env("EPOCHGRID_PROFILE", "production")
        .env("EPOCHGRID_TLS_MIN_VERSION", "1.3")
        .env("EPOCHGRID_TLS_FIRST", if first { "true" } else { "false" })
        .env_remove("EPOCHGRID_TLS_CA_PATH")
        .env_remove("SSL_CERT_FILE")
        .env_remove("SSL_CERT_DIR");
    if let Some(path) = ca {
        command.env("EPOCHGRID_TLS_CA_PATH", path);
    }
}
pub(super) async fn run(command: &mut Command, input: &[u8]) -> Result<Output> {
    let mut stdin = tempfile::tempfile()?;
    stdin.write_all(input)?;
    stdin.seek(SeekFrom::Start(0))?;
    let mut out = tempfile::tempfile()?;
    let mut err = tempfile::tempfile()?;
    let mut child = Process(
        command
            .stdin(stdin)
            .stdout(out.try_clone()?)
            .stderr(err.try_clone()?)
            .spawn()?,
    );
    let status = tokio::time::timeout(Duration::from_secs(15), async {
        loop {
            if let Some(status) = child.0.try_wait()? {
                return Ok::<_, anyhow::Error>(status);
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .context("TLS test subprocess timed out")??;
    out.seek(SeekFrom::Start(0))?;
    err.seek(SeekFrom::Start(0))?;
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    out.take(131072).read_to_end(&mut stdout)?;
    err.take(131072).read_to_end(&mut stderr)?;
    Ok(Output {
        status,
        stdout,
        stderr,
    })
}
async fn openssl(root: &Path, args: &[&str]) -> Result<()> {
    let output = run(Command::new("openssl").current_dir(root).args(args), &[]).await?;
    ensure!(
        output.status.success(),
        "certificate fixture failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}
pub(super) async fn certificates(root: &Path) -> Result<()> {
    openssl(
        root,
        &[
            "req",
            "-x509",
            "-newkey",
            "ec",
            "-pkeyopt",
            "ec_paramgen_curve:P-256",
            "-nodes",
            "-keyout",
            "ca.key",
            "-out",
            "ca.pem",
            "-days",
            "2",
            "-subj",
            "/CN=EpochGrid Test CA",
            "-addext",
            "basicConstraints=critical,CA:TRUE",
            "-addext",
            "keyUsage=critical,keyCertSign,cRLSign",
        ],
    )
    .await?;
    openssl(
        root,
        &[
            "req",
            "-x509",
            "-newkey",
            "ec",
            "-pkeyopt",
            "ec_paramgen_curve:P-256",
            "-nodes",
            "-keyout",
            "wrong.key",
            "-out",
            "wrong.pem",
            "-days",
            "2",
            "-subj",
            "/CN=Unrelated CA",
            "-addext",
            "basicConstraints=critical,CA:TRUE",
            "-addext",
            "keyUsage=critical,keyCertSign,cRLSign",
        ],
    )
    .await?;
    std::fs::write(
        root.join("extensions"),
        "basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\nextendedKeyUsage=serverAuth\nsubjectAltName=DNS:localhost\n",
    )?;
    for leaf in ["server", "rotated"] {
        openssl(
            root,
            &[
                "req",
                "-new",
                "-newkey",
                "ec",
                "-pkeyopt",
                "ec_paramgen_curve:P-256",
                "-nodes",
                "-keyout",
                &format!("{leaf}.key"),
                "-out",
                &format!("{leaf}.csr"),
                "-subj",
                "/CN=localhost",
            ],
        )
        .await?;
        openssl(
            root,
            &[
                "x509",
                "-req",
                "-in",
                &format!("{leaf}.csr"),
                "-CA",
                "ca.pem",
                "-CAkey",
                "ca.key",
                "-CAcreateserial",
                "-days",
                "2",
                "-extfile",
                "extensions",
                "-out",
                &format!("{leaf}.pem"),
            ],
        )
        .await?;
    }
    Ok(())
}
pub(super) fn cli(root: &Path, url: &str, name: &str, ca: Option<&Path>, first: bool) -> Command {
    let binary = crate::service_binary().with_file_name("epochgrid");
    let mut command = Command::new(binary);
    command
        .arg("--home")
        .arg(root.join(name))
        .args(["--server", url]);
    production(&mut command, ca, first);
    command
}
pub(super) fn backend(root: &Path, url: &str, ca: Option<&Path>, first: bool) -> Command {
    let mut command = Command::new(crate::service_binary());
    command
        .arg("--home")
        .arg(root.join("backend"))
        .args([
            "--server",
            url,
            if root.join("backend/backend-roles.json").exists() {
                "serve-authority"
            } else {
                "serve"
            },
            "--auth-config",
        ])
        .arg(root.join("backend/auth.json"));
    production(&mut command, ca, first);
    command
}
pub(super) fn daemon(mut command: Command, log: &Path) -> Result<Process> {
    let log = File::options().create(true).append(true).open(log)?;
    Ok(Process(
        command.stdout(log.try_clone()?).stderr(log).spawn()?,
    ))
}
fn broker(root: &Path, port: u16, first: bool, leaf: &str) -> Result<Process> {
    let config = format!(
        "listen: 127.0.0.1:{port}\nmax_payload: 65536\njetstream {{store_dir: \"{}\"}}\ntls {{cert_file: \"{}\",key_file: \"{}\",min_version: \"1.2\",handshake_first: {first}}}\n{}",
        root.join("js").display(),
        root.join(format!("{leaf}.pem")).display(),
        root.join(format!("{leaf}.key")).display(),
        std::fs::read_to_string(root.join("backend/nats-reference.conf"))?
    );
    std::fs::write(root.join("nats.conf"), config)?;
    let mut command = Command::new(std::env::var("NATS_SERVER")?);
    command.arg("-c").arg(root.join("nats.conf"));
    daemon(command, &root.join("nats.log"))
}
async fn ready(port: u16, process: &mut Process) -> Result<()> {
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            ensure!(process.0.try_wait()?.is_none(), "TLS NATS process exited");
            if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
                return Ok::<_, anyhow::Error>(());
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .context("TLS listener did not start")?
}
pub(super) fn success(output: Output) -> Result<()> {
    ensure!(
        output.status.success(),
        "production TLS command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(())
}
// One-shot TLS-first NATS peers let the test observe the exact client alert.
// A connection refusal or a hung reconnect must never count as a trust rejection.
fn tls_peer(
    root: &Path,
    leaf: &str,
    versions: &[&'static async_nats::rustls::SupportedProtocolVersion],
) -> Result<async_nats::rustls::ServerConnection> {
    use async_nats::rustls::{
        self,
        pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject},
    };
    let certs = CertificateDer::pem_file_iter(root.join(format!("{leaf}.pem")))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let key = PrivateKeyDer::from_pem_file(root.join("server.key"))?;
    let config = rustls::ServerConfig::builder_with_provider(std::sync::Arc::new(
        #[allow(deprecated, reason = "Explicit ring provider for the reviewed TLS profile, without post-quantum groups")]
        rustls::crypto::ring::default_provider(),
    ))
    .with_protocol_versions(versions)?
    .with_no_client_auth()
    .with_single_cert(certs, key)?;
    Ok(rustls::ServerConnection::new(std::sync::Arc::new(config))?)
}

fn accept_peer(listener: TcpListener) -> Result<std::net::TcpStream> {
    listener.set_nonblocking(true)?;
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let socket = loop {
        match listener.accept() {
            Ok((socket, _)) => break socket,
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                ensure!(
                    std::time::Instant::now() < deadline,
                    "TLS peer accept deadline"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => return Err(error.into()),
        }
    };
    socket.set_read_timeout(Some(Duration::from_secs(3)))?;
    socket.set_write_timeout(Some(Duration::from_secs(3)))?;
    Ok(socket)
}

fn expect_alert(
    listener: TcpListener,
    mut peer: async_nats::rustls::ServerConnection,
    expected: async_nats::rustls::AlertDescription,
) -> Result<()> {
    let mut socket = accept_peer(listener)?;
    let error = peer
        .complete_io(&mut socket)
        .expect_err("untrusted TLS handshake succeeded");
    ensure!(
        matches!(error.get_ref().and_then(|e| e.downcast_ref::<async_nats::rustls::Error>()),
            Some(async_nats::rustls::Error::AlertReceived(alert)) if *alert == expected),
        "expected TLS alert {expected:?}, received {error}"
    );
    Ok(())
}

fn greet(
    mut connection: async_nats::rustls::ServerConnection,
    mut socket: std::net::TcpStream,
    expected: async_nats::rustls::ProtocolVersion,
    discovered: &[String],
    done: std::sync::mpsc::Receiver<()>,
) -> Result<()> {
    use std::io::{BufRead, BufReader};
    connection.complete_io(&mut socket)?;
    ensure!(
        connection.protocol_version() == Some(expected),
        "unexpected negotiated TLS version"
    );
    let info = serde_json::json!({
        "server_id": "test", "server_name": "trust-test", "version": "2.14.5",
        "host": "localhost", "port": socket.local_addr()?.port(), "max_payload": 65536,
        "proto": 1, "headers": true, "connect_urls": discovered
    });
    let mut stream = async_nats::rustls::StreamOwned::new(connection, socket);
    write!(stream, "INFO {info}\r\n")?;
    stream.flush()?;
    let mut stream = BufReader::new(stream);
    for _ in 0..3 {
        let mut line = String::new();
        ensure!(stream.read_line(&mut line)? > 0, "TLS fixture EOF");
        if line == "PING\r\n" {
            stream.get_mut().write_all(b"PONG\r\n")?;
            stream.get_mut().flush()?;
            done.recv_timeout(Duration::from_secs(5))?;
            return Ok(());
        }
    }
    anyhow::bail!("TLS fixture did not receive PING")
}

async fn trust_probe(root: &Path) -> Result<()> {
    use async_nats::rustls::{AlertDescription, version::TLS13};
    // Fixed past validity avoids sleeps, clock changes and a zero-day leaf race.
    std::fs::write(root.join("index.txt"), "")?;
    std::fs::write(root.join("serial"), "1000\n")?;
    std::fs::write(
        root.join("fixture-ca.cnf"),
        "[ca]
default_ca=fixture
[fixture]
database=index.txt
serial=serial
new_certs_dir=.
certificate=ca.pem
private_key=ca.key
default_md=sha256
policy=subject
[subject]
commonName=supplied
",
    )?;
    openssl(
        root,
        &[
            "ca",
            "-batch",
            "-config",
            "fixture-ca.cnf",
            "-in",
            "server.csr",
            "-startdate",
            "200101000000Z",
            "-enddate",
            "200102000000Z",
            "-extfile",
            "extensions",
            "-notext",
            "-out",
            "expired.pem",
        ],
    )
    .await?;
    openssl(
        root,
        &[
            "x509",
            "-req",
            "-in",
            "server.csr",
            "-CA",
            "wrong.pem",
            "-CAkey",
            "wrong.key",
            "-CAcreateserial",
            "-days",
            "2",
            "-extfile",
            "extensions",
            "-out",
            "untrusted.pem",
        ],
    )
    .await?;
    let policy = TlsConfig {
        ca_path: Some(root.join("ca.pem")),
        first: true,
        ..Default::default()
    };
    let expired = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("tls://localhost:{}", expired.local_addr()?.port());
    let leaf = tls_peer(root, "expired", &[&TLS13])?;
    let serving = tokio::task::spawn_blocking(move || {
        expect_alert(expired, leaf, AlertDescription::CertificateExpired)
    });
    let result = policy
        .apply(&url, async_nats::ConnectOptions::new())?
        .connect(&url)
        .await;
    serving.await??;
    ensure!(result.is_err(), "expired TLS leaf accepted");

    let initial = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("tls://localhost:{}", initial.local_addr()?.port());
    let other = TcpListener::bind("127.0.0.1:0")?;
    let advertised = format!("localhost:{}", other.local_addr()?.port());
    let trusted = tls_peer(root, "server", &[&TLS13])?;
    let untrusted = tls_peer(root, "untrusted", &[&TLS13])?;
    let (finish, done) = std::sync::mpsc::channel();
    let serving = tokio::task::spawn_blocking(move || {
        greet(
            trusted,
            accept_peer(initial)?,
            async_nats::rustls::ProtocolVersion::TLSv1_3,
            &[advertised],
            done,
        )?;
        expect_alert(other, untrusted, AlertDescription::UnknownCA)
    });
    let client = policy
        .apply(&url, async_nats::ConnectOptions::new().max_reconnects(4))?
        .connect(&url)
        .await?;
    finish.send(())?;
    serving.await??;
    ensure!(
        client
            .statistics()
            .connects
            .load(std::sync::atomic::Ordering::Relaxed)
            == 1,
        "untrusted discovered peer admitted"
    );
    Ok(())
}

// A tiny TLS-1.2-only NATS greeting fixture checks negotiation, not just parsing
// the minimum-version option. Every socket and synchronization wait is bounded.
async fn minimum_version_probe(
    root: &Path,
    minimum: epochgrid_core::tls::MinimumVersion,
) -> Result<()> {
    let server = tls_peer(root, "server", &[&async_nats::rustls::version::TLS12])?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let url = format!("tls://localhost:{}", listener.local_addr()?.port());
    let options = TlsConfig {
        ca_path: Some(root.join("ca.pem")),
        minimum,
        first: true,
        ..Default::default()
    }
    .apply(
        &url,
        async_nats::ConnectOptions::new().connection_timeout(Duration::from_secs(3)),
    )?;
    let (finish, done) = std::sync::mpsc::channel();
    let serving = tokio::task::spawn_blocking(move || {
        greet(
            server,
            accept_peer(listener)?,
            async_nats::rustls::ProtocolVersion::TLSv1_2,
            &[],
            done,
        )
    });
    let connected = options.connect(&url).await;
    let _ = finish.send(());
    let server_result = serving.await?;
    match minimum {
        epochgrid_core::tls::MinimumVersion::Tls12 => {
            connected?;
            server_result?;
        }
        epochgrid_core::tls::MinimumVersion::Tls13 => {
            ensure!(
                connected.is_err() && server_result.is_err(),
                "TLS 1.3 minimum accepted a TLS 1.2-only peer"
            );
        }
    }
    Ok(())
}

#[tokio::test]
#[ignore = "requires built binaries, openssl and nats-server; run via verify.sh nats"]
async fn production_tls_enrollment_negative_trust_and_certificate_rotation() -> Result<()> {
    tokio::time::timeout(Duration::from_secs(120), workflow())
        .await
        .context("TLS workflow exceeded 120s")?
}
async fn workflow() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let root = temp.path();
    certificates(root).await?;
    trust_probe(root).await?;
    minimum_version_probe(root, epochgrid_core::tls::MinimumVersion::Tls13).await?;
    minimum_version_probe(root, epochgrid_core::tls::MinimumVersion::Tls12).await?;
    let ca = root.join("ca.pem");
    let wrong = root.join("wrong.pem");
    let mut init = Command::new(crate::service_binary());
    production(&mut init, None, false);
    success(
        run(
            init.arg("--home")
                .arg(root.join("backend"))
                .arg("auth-init"),
            &[],
        )
        .await?,
    )?;
    let admin = nkeys::KeyPair::new_user();
    let auth_config = epochgrid_core::auth_callout::Config::load(&root.join("backend/auth.json"))?;
    let snippet_path = root.join("backend/nats-reference.conf");
    let snippet = std::fs::read_to_string(&snippet_path)?
        .replace(
            "\"EPOCHGRID\" { jetstream: enabled }",
            &format!(
                "\"EPOCHGRID\" {{ jetstream: enabled, users: [{{nkey: \"{}\"}}] }}",
                admin.public_key()
            ),
        )
        .replace(
            &format!("auth_users: [\"{}\"]", auth_config.connection.public_key),
            &format!(
                "auth_users: [\"{}\", \"{}\"]",
                auth_config.connection.public_key,
                admin.public_key()
            ),
        );
    std::fs::write(snippet_path, snippet)?;
    let port = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
    let url = format!("tls://localhost:{port}");
    let mut nats = broker(root, port, false, "server")?;
    ready(port, &mut nats).await?;
    let admin_client = TlsConfig {
        ca_path: Some(ca.clone()),
        ..Default::default()
    }
    .apply(&url, async_nats::ConnectOptions::with_nkey(admin.seed()?))?
    .connect(&url)
    .await?;
    let js = async_nats::jetstream::new(admin_client);
    for resource in
        epochgrid_core::deployment::DeploymentManifest::load(&root.join("backend"))?.resources()
    {
        js.create_stream(resource).await?;
    }
    let mut worker = crate::role_fixture::Worker::setup(root, &url).await?;
    // Auth listener has exactly the same fail-closed profile as clients.
    for (endpoint, trust) in [
        (url.clone(), Some(wrong.as_path())),
        (format!("tls://127.0.0.1:{port}"), Some(ca.as_path())),
        (format!("nats://localhost:{port}"), None),
    ] {
        ensure!(
            !run(&mut backend(root, &endpoint, trust, false), &[])
                .await?
                .status
                .success(),
            "backend accepted invalid TLS configuration"
        );
    }
    let config_path = root.join("backend/auth.json");
    let original = std::fs::read(&config_path)?;
    let mut insecure: serde_json::Value = serde_json::from_slice(&original)?;
    insecure["development_plaintext"] = true.into();
    std::fs::write(&config_path, serde_json::to_vec(&insecure)?)?;
    let rejected = run(&mut backend(root, &url, Some(&ca), false), &[]).await?;
    ensure!(
        !rejected.status.success()
            && String::from_utf8_lossy(&rejected.stderr)
                .contains("development_transport_in_production"),
        "production accepted the development plaintext setting"
    );
    std::fs::write(&config_path, original)?;
    let mut service = daemon(
        backend(root, &url, Some(&ca), false),
        &root.join("service.log"),
    )?;
    worker.start().await?;
    let mut registry = AuthRegistry::open(&root.join("backend"))?;
    let token = registry.invite("alice", 60)?;
    let mut enrolled = false;
    for _ in 0..3 {
        let output = run(
            cli(root, &url, "alice", Some(&ca), false).args(["identity", "enroll"]),
            token.as_bytes(),
        )
        .await?;
        if output.status.success() {
            enrolled = true;
            break;
        }
        ensure!(
            service.0.try_wait()?.is_none(),
            "TLS backend exited: {}",
            std::fs::read_to_string(root.join("service.log"))?
        );
    }
    ensure!(enrolled, "production TLS enrollment did not complete");
    success(
        run(
            cli(root, &url, "alice", Some(&ca), false).args(["identity", "register"]),
            &[],
        )
        .await?,
    )?;
    for (endpoint, trust) in [
        (url.clone(), None),
        (url.clone(), Some(wrong.as_path())),
        (format!("tls://127.0.0.1:{port}"), Some(ca.as_path())),
        (format!("nats://localhost:{port}"), None),
    ] {
        let rejected = run(
            cli(root, &endpoint, "alice", trust, false).args(["identity", "register"]),
            &[],
        )
        .await?;
        ensure!(
            !rejected.status.success(),
            "client accepted invalid TLS configuration"
        );
        if trust == Some(wrong.as_path()) {
            ensure!(
                String::from_utf8_lossy(&rejected.stderr).contains("Keep TLS enabled"),
                "wrong CA lacks safe recovery guidance"
            );
        }
    }
    let mut development_tls = cli(root, &url, "alice", Some(&wrong), false);
    development_tls
        .env("EPOCHGRID_PROFILE", "development")
        .args(["identity", "register"]);
    ensure!(
        !run(&mut development_tls, &[]).await?.status.success(),
        "development mode bypassed TLS trust checks"
    );
    // Verify native-root loading without changing host trust or global test env.
    let mut native = cli(root, &url, "alice", None, false);
    native
        .env("SSL_CERT_FILE", &ca)
        .env("SSL_CERT_DIR", root.join("empty-roots"))
        .args(["identity", "register"]);
    std::fs::create_dir(root.join("empty-roots"))?;
    success(run(&mut native, &[]).await?)?;
    // Explicit TLS 1.2 minimum still negotiates with a modern server.
    let mut compatible = cli(root, &url, "alice", Some(&ca), false);
    compatible
        .env("EPOCHGRID_TLS_MIN_VERSION", "1.2")
        .args(["identity", "register"]);
    success(run(&mut compatible, &[]).await?)?;
    // A retained connection must reconnect through TLS after leaf rotation.
    let identity = IdentityStore::open(&root.join("alice"))?;
    let key = identity.nkey()?;
    let options = TlsConfig {
        ca_path: Some(ca.clone()),
        ..Default::default()
    }
    .apply(
        &url,
        async_nats::ConnectOptions::with_nkey(key.seed()?)
            .custom_inbox_prefix(format!("_INBOX.{}", key.public_key()))
            .connection_timeout(Duration::from_secs(3))
            .request_timeout(Some(Duration::from_secs(3))),
    )?;
    let connected = options.connect(&url).await?;
    connected.flush().await?;
    drop(nats);
    nats = broker(root, port, false, "rotated")?;
    ready(port, &mut nats).await?;
    tokio::time::timeout(Duration::from_secs(12), async {
        loop {
            if connected.flush().await.is_ok()
                && epochgrid_core::transport::register(&connected, identity.registration()?)
                    .await
                    .is_ok()
            {
                return Ok::<_, anyhow::Error>(());
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .context("certificate rotation did not reconnect")??;
    drop(connected);
    drop(identity);
    success(
        run(
            cli(root, &url, "alice", Some(&ca), false).args(["identity", "register"]),
            &[],
        )
        .await?,
    )?;
    drop(service);
    worker.set_running(false)?;
    drop(nats);
    // TLS-first protects INFO as well as credentials; both binaries use this mode.
    nats = broker(root, port, true, "rotated")?;
    ready(port, &mut nats).await?;
    service = daemon(
        backend(root, &url, Some(&ca), true),
        &root.join("service.log"),
    )?;
    worker.tls_first = true;
    worker.start().await?;
    tokio::time::timeout(Duration::from_secs(12), async {
        loop {
            let output = run(
                cli(root, &url, "alice", Some(&ca), true).args(["identity", "register"]),
                &[],
            )
            .await?;
            if output.status.success() {
                return Ok::<_, anyhow::Error>(());
            }
            ensure!(
                service.0.try_wait()?.is_none(),
                "TLS-first backend exited: {}",
                std::fs::read_to_string(root.join("service.log"))?
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    })
    .await
    .with_context(|| {
        format!(
            "TLS-first readiness failed: {}",
            std::fs::read_to_string(root.join("service.log")).unwrap_or_default()
        )
    })??;
    ensure!(service.0.try_wait()?.is_none());
    ensure!(
        !std::fs::read_to_string(root.join("nats.conf"))?.contains(
            &IdentityStore::open(&root.join("alice"))?
                .nkey()?
                .public_key()
        )
    );
    Ok(())
}
