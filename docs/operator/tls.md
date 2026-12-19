# Production TLS profile — Milestone 23

The shared TLS profile and live validation are implemented. This transport
milestone provides transport protection; Milestone 22 now integrates dynamic messaging. See the
[current status and validation summary](../milestones.md).

## Design

All EpochGrid-owned NATS connection paths must share one TLS policy, including
normal client reconnects, enrollment-token connections, the backend control
connection and the Auth Callout listener. The default profile is production.
Production requires an explicit `tls://` endpoint and `require_tls(true)` on the
NATS connection options, so discovered/reconnected endpoints cannot downgrade it.
Certificate verification uses rustls and the endpoint hostname/IP SAN; there is
no insecure verifier, hostname override or plaintext fallback.

Configuration is shared by `epochgrid` and `epochgrid-service`:

| Variable | Default | Meaning |
| --- | --- | --- |
| `EPOCHGRID_PROFILE` | `production` | `production` or explicitly `development` |
| `EPOCHGRID_TLS_CA_PATH` | unset | PEM trust bundle; replaces system roots for this process |
| `EPOCHGRID_TLS_MIN_VERSION` | `1.3` | `1.3`, or `1.2` to allow both TLS 1.2 and 1.3 |
| `EPOCHGRID_TLS_FIRST` | `false` | Set `true` only when the NATS listener uses TLS-first |
| `EPOCHGRID_NATS_URL` / `--server` | local development address | Use `tls://nats.example.org:4222` for production |

Unknown values, invalid/empty bundles and unsupported schemes fail closed. An
explicit development profile permits `nats://` fixtures and emits a warning;
TLS endpoints still verify certificates in development. The static backend fixture
also requires `--dev-static`. Dynamic plaintext fixtures additionally require
`auth.json.development_plaintext=true`; that setting is rejected in production.
No private client key is reused as a TLS identity. mTLS is not required here.

## Operator-owned configuration

Add TLS to the appropriate existing client listener; do not replace the fabric's
accounts, authorization or cluster configuration:

```text
tls {
  cert_file: "/etc/nats/tls/server-chain.pem"
  key_file: "/etc/nats/tls/server-key.pem"
  min_version: "1.3"
}
```

The certificate SAN must match the endpoint DNS name, including any server names
advertised for reconnect/discovery. Connecting to an IP requires
that IP in the certificate's IP SAN. A custom CA does not bypass hostname checking.
NATS's standard handshake begins with public INFO metadata, then TLS protects
CONNECT credentials and subsequent traffic. TLS-first additionally encrypts that
initial metadata; configure `handshake_first: true` on the NATS TLS block and
`EPOCHGRID_TLS_FIRST=true` on every relevant EpochGrid process.

```bash
export EPOCHGRID_PROFILE=production
export EPOCHGRID_NATS_URL=tls://nats.example.org:4222
# Omit for certificates issued by an OS-trusted CA:
export EPOCHGRID_TLS_CA_PATH=/etc/epochgrid/fabric-ca.pem
epochgrid-service --home /var/lib/epochgrid serve --auth-config /etc/epochgrid/auth.json
```

Set the same transport variables for client enrollment and subsequent client use.
Do not put enrollment tokens, NKey seeds or TLS private keys in endpoint URLs.

## Rotation and compatibility

Leaf certificate rotation under an already trusted CA is accepted on subsequent
TLS handshakes; automatic reconnect retains certificate/name verification and the
minimum TLS version. EpochGrid does not reload or restart an adopter's NATS server.
An operator reload to install rotated certificates is a TLS maintenance operation,
not a requirement of device admission or revocation.

For CA rotation, distribute a bundle containing both old and new CAs, restart the
EpochGrid processes to load that trust configuration, rotate the NATS certificate,
then remove the old CA and restart the EpochGrid processes again. Existing
connections do not hot-reload trust files. Restart does not recreate MLS groups.
TLS session settings do not enable early application data (0-RTT).

### Planned CA change

Use this sequence for a planned change while the current root remains
trusted. For suspected key compromise, stop and involve the PKI owner.
Do not extend trust in a suspect CA to preserve availability.

1. Record the exact deployment inventory, broker nodes, client-facing names,
   TLS-first settings, current root fingerprints and certificate expiry.
   Obtain the new trust anchor independently from the PKI owner. Keep the
   old configuration available until the change is accepted. Only the
   broker operator handles server keys. Before staging trust, ask the PKI
   owner to check the replacement CA has CA basic constraints and certificate
   signing key usage. Validate the final chain and DNS SAN with a strict
   check such as `openssl verify -x509_strict -purpose sslserver -verify_hostname "$BROKER_DNS" -CAfile "$NEW_ROOT" -untrusted "$INTERMEDIATES" "$LEAF"`.
   Omit `-untrusted "$INTERMEDIATES"` for a directly signed leaf. Restart
   the rehearsal from the original trust state if the replacement CA changes.
2. Stage separate old-only, overlap and new-only trust files. The overlap
   file contains both verified CA chains in PEM format. Check readability
   under each actual UID. Set `EPOCHGRID_TLS_CA_PATH` to the overlap file
   on each native host, or set `EPOCHGRID_CA_FILE` to its host path for
   Compose. Recreate containers after a bind source changes. A single-file
   mount can retain an old inode after an atomic file replacement.
3. Perform the [ordered restart](routine-restart.md) and reopen clients
   against the original server certificate. Confirm both role statuses,
   both online reports and a new client connection. If any fail, leave
   the original server certificate in place and restore the previous
   verified client settings.
4. Schedule an interruption. Quiesce clients, stop control then authority
   and confirm clean exits. A broker reload can disconnect authorization
   subscriptions. During a JWT/R1 rehearsal a fresh client saw
   `no responders` immediately after reload. Keep the overlap files.
   Have the operator install the new leaf and chain. Test a fresh connection
   with new-only trust before retiring the old root. Check each advertised
   endpoint using the correct SAN. With independent roots and no alternate
   valid chain, a disposable old-only client must fail. A previously
   established connection cannot demonstrate which CA is now required.
5. Start authority with overlap trust, require reconciliation, then start
   control. Repeat online validation and fresh client admission on each
   endpoint. Pause on missing responders even if the TLS probe succeeded.
   After successful admission, switch to new-only trust, recreate
   roles and clients, and repeat the ordered restart checks. Retain the
   original identities and verify a new send and the previously accepted
   history. Record each endpoint's result and the trust phase without
   recording private material.

For R3 coordinate route trust separately with the broker operator. Confirm
quorum and replica catch-up between node changes. Test all three endpoints
with repeated `--endpoint` options. For operator-JWT keep the resolver,
account delegations and service JWT unchanged during a TLS-only change.
A client TLS check cannot establish inter-server trust or resolver health.

async-nats 0.50.0 re-exports rustls and accepts a custom ClientConfig. Its connector
uses the endpoint host for verification and honors required TLS on reconnect.
The pinned version also attempts native root loading even with a custom config;
errors from that platform loader fail the connection rather than bypassing trust.
Keep a working platform certificate-store installation on the host.

References: [NATS TLS configuration](https://docs.nats.io/running-a-nats-service/configuration/securing_nats/tls)
and [async-nats connection options](https://docs.rs/async-nats/0.50.0/async_nats/struct.ConnectOptions.html).


For handshake failures, check the certificate chain, SAN and trust-bundle path
first. An EOF or timeout can also indicate a TLS-first mismatch; both ends must
use the same handshake mode. Never resolve these errors by disabling verification.
The tests generate short-lived fixtures with OpenSSL and do not install their CAs
into the host trust store. The NATS integration suite exercises the actual client
and service binaries in production mode even though older fixtures use development.


Live regression coverage verifies custom-CA enrollment and registration, native
trust loading, wrong CA and wrong hostname rejection on both binaries, production
plaintext/development-setting rejection, preserved trust checks in development,
TLS-1.2-only peer rejection by the default TLS 1.3 minimum, explicit TLS 1.2
negotiation, retained-connection leaf rotation, and TLS-first client/service restart.

The AQ-TLS-02 fixture uses a trusted TLS-first peer to advertise a second
localhost endpoint, then disconnects. The second peer serves a matching-name
certificate from an unrelated CA. The test requires an explicit unknown-CA
alert and exactly one successful admission. A separate expired leaf signed by
the trusted CA must produce a certificate-expired alert. Refusal, EOF and
timeouts cannot satisfy either assertion. These are local test peers and do
not require changes to operator trust stores or the system clock.
