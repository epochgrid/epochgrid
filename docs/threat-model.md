# Threat model

## Scope and evidence

This model covers fresh Linux deployments with verified TLS, operator-owned
NATS, dynamic admission and separate authority and control accounts. The
operator controls broker availability, routing and retention. Host administrators
with access to a client process or its unlocked credentials are inside the
endpoint trust boundary. Broker-only access and endpoint administration have
different consequences. An invited service that receives plaintext is an endpoint.

| Security question | What to check | Where the assurance stops |
| --- | --- | --- |
| Can a network observer read the transport? | AQ-TLS-01/02 check configuration and trust refusal. Check every advertised endpoint and the TLS-first setting. | The broker terminates TLS. Standard NATS INFO precedes TLS. A trusted server can observe metadata. |
| Can a broker read chat content? | AQ-OUTPUT-01 inspects a selected CHAT publication and process output for known markers. Require delivery to Bob as a positive control. | Exact byte searches miss transformed disclosures. A participant can disclose content. These checks cannot establish forward secrecy. |
| Can a control worker grant access independently? | AQ-WORKER-02 checks worker grants. AQ-WORKER-01 checks admission after worker loss and recovery. | A live worker sees forwarded requests and can disrupt service. Worker loss does not invalidate every existing connection. |
| What happens after device revocation? | AQ-GROUP-02 checks changed authorization. Require explicit fresh broker refusal on each endpoint and successful registration by a retained client. | Existing claims may outlive the decision. Group exclusion depends on a separate MLS transition. |
| What survives a storage failure? | AQ-AUDIT-01/02 check authorization changes and retained intent. AQ-CONFIDENTIALITY-01/02 check encrypted storage. | A local export is sensitive plaintext. Known gaps, editable records, file metadata and loss of unflushed observations remain. |
| Does a directory entry identify a person? | AQ-DIRECTORY-01/02/03 check checkpoint continuity, failed fingerprint comparison, sticky changes and expired discovery material. | First contact starts unverified. Compare all digits independently. A local checkpoint cannot rule out a split view between clients. |
| What does recovery restore? | AQ-RECOVERY-02/03 check administrative identity and retained trust decisions. AQ-AUDIT-04 through 07 check export, retention and failure handling. | Protect both recovery factors separately. Recovery cannot reconstruct MLS state, transcripts, deleted audit history or broker data. |
| Does a ready process establish delivery? | Compare local status with online validation and a fresh send and receive. AQ-DIAGNOSTICS-01 checks lease isolation. | A status socket can answer during a broker outage. A confirmed send cannot establish that a human read it. |

The [case inventory](../scripts/ci/adversarial-cases.json) names the unit
checks. The [qualification register](adversarial-qualification.md) distinguishes
historical results from current assertions. Apply evidence only to its tested
revision, distribution and topology. Dynamic attachments and live typing are
outside the alpha scope. Historical development behavior below is labeled
separately where it differs from dynamic deployments.

## Message confidentiality and identity

EpochGrid is designed to protect application message content from network
observers, NATS servers, JetStream compromise and broker administrators without
endpoint access.
The implemented two-device flow uses OpenMLS encryption. The fresh CLI acceptance
test verifies MLS PrivateMessage framing in CHAT and checks four known plaintext
markers and both client NKey seeds are absent from every stream payload, subject
and header, stopped broker/service files, and the captured service log. This is evidence for that tested
path, not a production security audit or proof for every possible execution.

The project aims to inherit MLS forward secrecy and post-compromise security when
correctly implemented, including exclusion of removed members from future epochs.
Milestone 14 implements removal and tests future-epoch exclusion. Explicit key
updates and comprehensive post-compromise lifecycle security testing remain pending.

Implemented boundaries include independent NATS/MLS keys, NKey network
authentication, signed registration and operator enrollment, verified discovery,
one-use KeyPackage reservation, authenticated Welcome senders, encrypted MLS
application/Commit traffic, device-specific mailbox consumption, transactional
local state and replay suppression. The identity service is trusted for enrollment
and metadata, but not message confidentiality. A signature proves key possession,
not human identity. Milestone 13 adds the bounded directory protections described
below; first contact and cross-client split views remain significant limitations.

Milestone 28 separates the network control worker from the authorization authority
using distinct Linux UIDs, private homes/keyrings and peer-authenticated local IPC.
The worker can read forwarded metadata/tokens, disrupt requests and forge replies,
but has no issuer/signing key, authorization database key, or JetStream/KV mutation
grant. The authority independently validates original requests and performs
consumer reconciliation. New admission also requires a current worker lease.
Authority compromise remains authorization compromise; OS/root compromise and
process-memory protection are outside this boundary. See the
[role contract](backend-role-contract.md) for exact capabilities and qualification
status. This separation does not grant either role MLS content access.

Not hidden: subjects, timing, sizes, connection metadata, usernames, group names
inside MLS group IDs, public credentials/KeyPackages, or traffic analysis.
The explicitly selected development Compose profile has no TLS and binds loopback.
NKeys do not encrypt transport. Milestone 23 requires verified TLS by default for
all shipped network paths; [TLS configuration](operator/tls.md) explains trust,
minimum version and rotation. Dynamic CLI/TUI chat is implemented. Independent operator acceptance
and alpha publication remain open.

Development group permissions use namespace wildcards, so enrolled devices can
observe unrelated lab ciphertext or inject invalid traffic. MLS rejects invalid
content. Dynamic CLI/TUI clients use exact group grants and backend-owned filtered
consumers. They cannot publish to another inbox, read another consumer or create
consumers; signed Welcome relay checks current group membership. Static fixtures
still permit peer-inbox publication. Capacity limits bound selected resources. Sustained traffic or reservation
pressure can still deny service.

Endpoint compromise can expose private keys and the retained plaintext transcript.
MLS key erasure does not erase the separately retained local plaintext history.
Standalone NATS device/backend credentials use Linux Secret Service with encrypted
D-Bus sessions and checked public-key bindings. SQLCipher encrypts MLS private
state, transcripts and backend registry data with independent random Secret Service
keys, including journal/WAL page payloads. Temporary SQL state stays in memory;
file sizes, names, public references and sidecar structure remain visible. Unix
directories/files use 0700/0600 and OS file locks. See [secret storage](secret-storage.md) for the keyring boundary.
Use a dedicated private directory on a trusted filesystem. Windows ACL integration
is not implemented. Future adapters may support macOS
Keychain/Secure Enclave, Windows CNG/TPM and mobile secure keystores.

Local transactions couple OpenMLS changes to the ciphertext outbox and deduplication
markers. These are not distributed transactions. Outbox retries can duplicate a
publish beyond NATS's deduplication window; recipients suppress exact copies.
Milestone 8 stages ciphertext before a confirmed ACK and atomically commits the
receive ratchet, transcript and local delivery marker. Lost ACKs, storage failures,
ordered replay, duplicate packets and restart are covered by targeted tests.
Invalid/undecryptable packets are retained in local quarantine so they cannot
block valid history. Other groups' ciphertext remains staged until explicitly
processed; it inherits the existing shared lab visibility and storage/DoS risks.

Transcripts and a local undisplayed queue survive restart. A crash between output
and its local display marker may repeat terminal output, but history is retained.
There is no distributed exactly-once display guarantee. Milestone 7 clients did not
retain plaintext, and their already-consumed messages are shown as unavailable.
Broker deletion, finite retention and physical power loss can interrupt recovery. Milestone 12 adds ordered catch-up across membership additions. Backups
restoring old ratchet state are not safe recovery. No exactly-once delivery or comprehensive crash-safety claim is
made. Key rotation and package replenishment/expiry remain open. Milestone 15
recovers control credentials and trust metadata without restoring old ratchets.

Milestone 10's [acceptance matrix](mvp-acceptance.md) records the completed MVP
checks. A plaintext-marker scan is a regression detector, not proof of semantic
security or absence of every possible key leak. It does not detect arbitrary
transformed/encoded leaks or audit memory, side channels, dependency vulnerabilities
or remote deployments. Tests do not claim to hide public identity metadata, prove
forward secrecy/post-compromise recovery, or protect an already compromised device.

Milestone 11's TUI retains the same cryptographic and authorization boundaries.
Offline sends persist ciphertext and the SQLCipher-encrypted local transcript;
uncommitted composition is volatile. Incoming terminal control bytes are escaped,
and bracketed paste does not execute commands automatically. Normal tracing output
is disabled in TUI mode to avoid leaking content or corrupting terminal rendering;
operation errors and quarantined-delivery counts are shown in the UI. Local unread
indicators describe channel navigation, not remotely authenticated reading.


Milestone 12 supports independent device leaves for the same logical user. A
compromised device exposes its own local state and can impersonate that device;
collapsing user labels does not make devices share keys. Enrollment is still trusted
to the operator/directory for initial authorization. Milestone 13 adds manual
verification, key-change detection and a bounded authenticated log. Milestone 14 adds signed revocation and MLS removal. A new device receives a Welcome for its join
epoch, not prior history. Earlier framed traffic is skipped without authentication
because the new device has no historical keys. Creator Commits are authenticated and
merged atomically with local progress. Offline ciphertext from before a membership
change may be undecryptable afterward. Transport suppression/reordering and development-only group
permission wildcards remain availability/metadata limitations. Revocation does not provide historical erasure. See [multi-device boundaries](multi-device.md).


Milestone 13 retains device fingerprints and a signed Merkle prefix checkpoint.
Manual verification requires an independently obtained complete fingerprint;
changed observed keys are sticky and block audited discovery/invitation/join.
Checkpoint rollback, prefix rewriting and signer changes are rejected. First contact
uses TOFU unless the operator key is pinned independently. No gossip/witness network,
freshness proof or global split-view detection is provided. A compromised signer can
append dishonest new identities; local database loss discards observed evidence.
The log and fingerprints do not prove human identity or retroactively verify every
existing MLS leaf. TUI audit failures are prominent; local transcripts remain
readable. The service still cannot read application plaintext. See [verification security boundaries](device-verification.md).


## Device revocation and group removal

For [dynamic admission](operator/auth-callout.md), track three distinct events.

1. The authority records signed revocation and denies fresh admission in the
   registry. Startup reconciles the signed log before admitting devices.
   Confirm broker authorization refusal alongside a retained client's success.
   A timeout or TLS failure alone says nothing about revocation.
2. An already issued device grant can remain usable until its expiry. Its
   configured lifetime is 2–60 seconds, default 30. That interval bounds the
   grant under an enforcing broker. It does not bound the time for every
   client to learn of revocation or a disconnected group to change epochs.
3. An active coordinator must advance the MLS group. Clients that know about
   revoked leaves block new encryption and queued old-epoch application
   ciphertext as described in the [revocation contract](device-revocation.md).
   Group removal cannot erase previously received plaintext or backups.

The older static development fixture edits one broker's authorization include
and uses a system-account reload credential. Dynamic EpochGrid deployments
leave broker configuration under operator control. A broker administrator
can defeat transport exclusion. Post-removal confidentiality depends on
the actual group transition and the conduct of remaining participants.

An active same-user
device or directory operator can authorize revocation. Signed revocation checkpoints
retain rollback evidence but do not prove freshness or prevent withheld revocations and
isolated split views. See [revocation design, upgrade and limitations](device-revocation.md).


## Encrypted recovery compromise

An encrypted recovery package contains the original device NKey and public
identity/trust metadata. Anyone obtaining the package and its separate random secret
can exercise that credential’s remaining fabric/control privileges, including
same-user revocation. The package omits all private MLS keys, group epochs, ratchets,
message history and private KeyPackages; it does not itself decrypt past or future
chat. The service and storage operators receive neither recovery secret nor plaintext.
Package size, file existence and any external storage metadata remain observable.

Recovered homes are explicitly administration-only. Fresh messaging devices need
independent keys, operator enrollment and re-invitation. Old-device revocation must
still be performed and cannot be undone by restoring an earlier export. If every
member’s MLS state is lost, the old group and its history cannot be recovered. No
claim is made that restoring a control credential proves the original endpoint was
destroyed, erases its plaintext, or establishes human account ownership.

The encrypted snapshot preserves directory pins, verified/changed fingerprints,
revocation evidence and warnings at export time. Later observations are lost; a
valid old package cannot prove freshness. Prefix checks retain their existing limited
rollback detection. A replacement messaging home starts with independent trust state;
use the recovered fingerprints and directory pin to verify it before invitations.
Secret files must be stored separately and protected by the user. Filesystem permissions,
zeroization of owned secret buffers and AEAD authentication do not protect a compromised
endpoint, swap or library/runtime copies. Tests cover wrong secrets, corruption,
transaction rollback, no MLS-state restoration, fresh-device messaging and continued
NATS revocation. They do not establish production readiness.


Milestone 16 protects attachments with client-side AES-256-GCM and puts the key,
filename, MIME and plaintext hash inside MLS. Object Store sees random names,
ciphertext, sizes, timing and ciphertext digests. A holder of an MLS-protected
manifest is an intentional attachment recipient. Revocation prevents future fabric
access but cannot erase already saved files, ciphertext copies or known DEKs.
Client expiration is an availability policy, not cryptographic timed erasure.

Local SQLCipher databases protect retained manifest DEKs; explicitly saved files are plaintext.
Recovery excludes both attachment keys and files. No automatic download, path derived
from a received filename, execution or preview is performed. Authenticating a file
proves byte integrity, not that a member-supplied file is safe to open. Shared lab
Object Store permissions allow active devices to observe ciphertext and corrupt or
fill the bucket; availability, per-object authorization and malware scanning are not
implemented. Native bucket retention/capacity and bounded transfers limit ordinary
resource use. All clients must be upgraded to render binary manifests safely.
See [attachment boundaries and validation](attachments.md).


Milestone 17 typing events use signed MLS-exporter encryption over Core NATS.
NATS sees routing, epoch, sender leaf index, timing and size, but not event contents.
No ephemeral event is stored in JetStream or SQLite. Unlike durable MLS messages,
these events have no per-event forward secrecy: compromise of an epoch exporter
secret exposes recorded events from that epoch. Signatures authenticate individual
current leaves. Revocation checks and epoch changes reject removed senders; offline
clients must first learn revocation. Activity expires within eight seconds, and is
advisory; bounded replay within that freshness window after restart remains possible.


Milestone 18 receipts are signed MLS-exporter-encrypted device claims over Core
NATS, inheriting the ephemeral transport's epoch-scoped secrecy and metadata
leakage. A read claim means client presentation, not proof of human attention;
a malicious group member can lie about delivery or reading. Unknown receipts
cannot create messages. Local compact receipt metadata is SQLCipher-encrypted and excluded
from recovery. Loss or non-overlapping online sessions can leave state unknown.
Previously observed receipts survive revocation as historical claims, not evidence
of current authorization. See [receipt semantics](receipts.md).


Milestone 19 stores replies, edits and reactions as new MLS-protected application
events. Only the original device can edit its text messages. Authenticated counters
make edit/reaction selection independent of transport ordering for the same event
set; they do not prevent infrastructure from withholding events or presenting
inconsistent histories. Editing does not erase historical content from recipients,
local plaintext logs or backups. The local event log is SQLCipher-encrypted, retained
for replay and excluded from recovery. Upgrade all clients together before using
the new application envelope.

## Service participants

An explicitly invited service is trusted with plaintext exactly like any other MLS
leaf. Compromise of its host exposes local history, retained secrets and attachments
metadata. Its operator can copy received content. A signed `USER/service` identity
provides visible disclosure but does not attest the running software. Arbitrary
automation can still run under ordinary identities.

The coordinator removes one service/device through an MLS Commit; correctly applied
removal excludes its keys from subsequent epochs. Already decrypted content and
delayed old-epoch ciphertext cannot be recalled. NATS group ACL limitations remain:
the identity can still authenticate and may receive ciphertext after channel removal.
Use the separate device-revocation workflow to disable fabric access. Remaining
members can deliberately forward plaintext. The reference runner processes commands
only after authenticated catch-up and uses atomic deduplication; infrastructure can
still deny service by withholding traffic. It exposes no backend plaintext interface.


Alpha authentication migration: static device users and BrokerControl reloads are
development-only (`--dev-static`). Dynamic admission verifies NATS-signed encrypted
callout requests, device nonce possession, canonical user/device binding, enabled and
revoked state, and current registry generation. Grants expire within a configured
2–60 seconds (default 30); revocation is bounded-latency, not immediate. Startup
reconciles the signed revocation log before allowing devices. Enrollment tokens are
single-device bearer credentials; interception before enrollment can hijack admission.
Use TLS and secure token delivery. Callout account/issuer/XKey compromise is highly
privileged. This does not replace manual MLS identity verification or transparency.
Dynamic group permissions and filtered durable delivery are implemented. Local key protection depends on the OS session and keyring boundaries above.

Milestone 22 policy projection: an active coordinator can sign public transport
membership updates. The service checks admission, policy generation and MLS epoch
monotonicity, but cannot validate private MLS group state from this metadata alone.
Transport membership is therefore defense in depth, not proof of MLS membership.
Revocation atomically removes projected access and selects the lowest remaining
leaf as coordinator. Existing NATS claims can retain their previous permissions until
expiry; MLS rekeying is performed by an active client coordinator during sync.
Durable consumer filters are reconciled before new admission. Changed filters
replay matching ciphertext and retain local deduplication; already delivered bytes
cannot be recalled. Policy metadata cannot prove that a malicious coordinator
performed the corresponding MLS transition. Signed Welcome relay checks current
coordinator, recipient membership and epoch; it provides no plaintext bypass.
The operator-managed backend integration connection uses a fixed 60-second lease, outside
the device revocation model, and must be protected and rotated by the operator.


TLS authenticates a server name under the configured CA trust, not the EpochGrid
user or MLS participant. A compromised trusted CA or fabric endpoint can still
observe metadata and public control-plane data; MLS protects application content.
Enrollment tokens must be delivered securely and are exposed to their authorized
control endpoint. INFO metadata is cleartext with the standard NATS handshake;
TLS-first protects it too. Reconnect keeps certificate verification enabled, but
changing a trust bundle requires a new process/connection configuration. The alpha
has no custom certificate pinning, CRL distribution or mandatory mTLS. Local state is protected separately by Milestone 25 SQLCipher storage; TLS does not
complete the broader [release gates](milestones.md).

## Resource exhaustion

The [capacity contract](operator/capacity.md) bounds retained registry growth,
normal outbox work, subscription counts and operator-owned broker storage. Quota
rejection preserves accepted state; signed snapshots remain complete. Authority
checks apply even to a compromised forwarding worker. Unauthenticated ingress
uses constant-sized rate state, and principal buckets are allocated only after
device authentication. Sustained overload can still deny service and backend
reconnection; closed admission, monotonic leases and explicit recovery remain
required. Logical page and payload budgets are not physical memory/disk quotas.

## Local operational diagnostics

The milestone 30 status socket authenticates kernel peer UIDs and accepts only
bounded, enumerated read operations. Authority-only aggregate registry usage never
crosses into the worker view. Status has no signing, broker, database or keyring
capability and never renews the worker lease. Fixed typed fields exclude private
content and raw error chains; even aggregates can reveal activity and should be
shared deliberately. Instance IDs are random per process and counters are volatile,
not audit evidence. Observation age and unknown states prevent cached usage or
connection failure being presented as current health. A permitted slow peer can
make status unavailable within its bounded request deadline; control/heartbeat
handling is independent. Coverage does not include unrelated legacy debug logs,
physical resource guarantees or the milestone 31 audit pipeline. See the
[operator diagnostic contract](operator/diagnostics.md).

Milestone 31 adds encrypted authority audit schema 3. Existing homes require a
stopped-authority `audit upgrade` before production validation. See the
[security audit contract](operator/audit.md) for storage bounds, coverage gaps, retention,
export permissions and failure behavior. Status exposes aggregate audit health;
only the authority account can export evidence.
