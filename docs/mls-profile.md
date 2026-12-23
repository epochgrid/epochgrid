# EpochGrid MLS implementation profile

## Public statement

EpochGrid uses OpenMLS 0.9.0 to implement MLS 1.0 group membership and
durable group messaging. Clients exchange encrypted MLS application messages
and membership commits. EpochGrid defines the directory, authorization,
delivery and application formats around MLS. Ephemeral events use keys from
the MLS exporter and a separate application format.

**Assurance level** — source review and same-library functional tests.
Full RFC conformance, interoperability with other MLS implementations and
independent security certification remain unverified. Use disposable data.

Reviewed 2026-12-23 against [alpha preparation revision 286b32a](https://github.com/epochgrid/epochgrid/tree/286b32a5a8df9968ae0493e13f06f10fd46490c6).
The additional peer test and CI requirements accompany this review.
Earlier qualification runs did not execute that test. The follow-up adds receiver-side member binding checks. Requalify the changed revision before release.

## RFC 9420 requirements matrix

[The protocol](https://www.rfc-editor.org/rfc/rfc9420.html) is the normative
reference. This matrix traces the supported application paths. It does not
enumerate every normative clause inside the library. **Exercised** means a
specific behavior was observed. **Delegated** identifies upstream work without
independent verification. The dispositions below apply only to the supported deployment model.
Case numbers below refer to the [test register](#functional-evidence).

| RFC 9420 | Requirement or decision | Implementation and evidence | Assessment |
| --- | --- | --- | --- |
| [§§2, 6](https://www.rfc-editor.org/rfc/rfc9420.html#section-6) | Encode typed MLS messages, authenticate before accepting content | [Messaging](../crates/epochgrid-core/src/messaging.rs) requires exact decoding, private framing, group and application type. 01, 03, 04 | Exercised for chat and Add commit |
| [§§5.1, 17.1](https://www.rfc-editor.org/rfc/rfc9420.html#section-17.1) | Support mandatory suite 0x0001 | [Identity](../crates/epochgrid-core/src/identity.rs) selects X25519, AES-128-GCM, SHA-256 and Ed25519. 04 checks the negotiated group suite | Exercised |
| [§5.3](https://www.rfc-editor.org/rfc/rfc9420.html#section-5.3) | Associate credentials with client identities | Signed registration binds BasicCredential bytes to user/device. Expected inviter checked at join. 02, 03 | Exercised at registration and join. See MLS-R2 for other members |
| [§7](https://www.rfc-editor.org/rfc/rfc9420.html#section-7) | Validate leaves and maintain the ratchet tree | OpenMLS validates KeyPackages and stages group changes. 03–05 exercise resulting membership | Tree algorithms delegated |
| [§§8–9](https://www.rfc-editor.org/rfc/rfc9420.html#section-8) | Derive epoch secrets, separate application keys and retire used material | OpenMLS manages ratchets. [Ephemeral events](ephemeral-events.md) use §8.5 export. 01, 06 | Schedule delegated. Retention policy in MLS-R3 |
| [§10.1](https://www.rfc-editor.org/rfc/rfc9420.html#section-10.1) | Validate KeyPackages before use | Identity and [delivery](../crates/epochgrid-core/src/delivery.rs) call MLS 1.0 validation. 02 checks persisted binding | Exercised. Replenishment deferred under MLS-R4 |
| [§11](https://www.rfc-editor.org/rfc/rfc9420.html#section-11) | Create a group with a distinct identifier and agreed parameters | [Groups](../crates/epochgrid-core/src/groups.rs) generates a random routing suffix and embeds the channel name. 04 checks joined ID | Exercised for fresh groups |
| [§12](https://www.rfc-editor.org/rfc/rfc9420.html#section-12) | Process proposals, commits and Welcome before installing state | [Epoch handling](../crates/epochgrid-core/src/epochs.rs) checks member sender and staged commit. [Rekey](../crates/epochgrid-core/src/rekey.rs) checks coordinator policy. 03, 05 and AQ-GROUP-03 | Exercised for Add and Remove |
| [§13](https://www.rfc-editor.org/rfc/rfc9420.html#section-13) | Handle capabilities and extensions | Both creation and join use the ratchet-tree extension. 04 joins without a separate tree | Exercised for this profile only |
| [§14](https://www.rfc-editor.org/rfc/rfc9420.html#section-14) | Resolve conflicting commits and establish acceptance before delivering Welcome | Coordinator policy and transactional outbox. 05 covers rollback and restart | See MLS-R1 |
| [§15](https://www.rfc-editor.org/rfc/rfc9420.html#section-15) | Encrypt application traffic and handle delayed messages | Private messages carry versioned events. 01 covers replay and restart. 05 checks the join epoch floor | Exercised in tested ordering. See MLS-R3 |
| [§16](https://www.rfc-editor.org/rfc/rfc9420.html#section-16) | Document transport, endpoint, metadata and service trust | [Threat model](threat-model.md), [TLS](operator/tls.md) and [revocation](device-revocation.md) | Operational assumptions. No general forward secrecy or post-compromise recovery claim |

## RFC 9750 architecture and responsibilities

[The published architecture](https://www.rfc-editor.org/rfc/rfc9750.html)
supersedes the [working draft](https://messaginglayersecurity.rocks/mls-architecture/draft-ietf-mls-architecture.html).
Its guidance is informational. Service labels describe functions, which can
span multiple processes.

| Responsibility | EpochGrid mapping | Operator or user consequence |
| --- | --- | --- |
| [Clients and groups, §§2–3](https://www.rfc-editor.org/rfc/rfc9750.html#section-3) | Each installation holds its own signing key and leaf. An invited service is also a member. | [Verify each device](device-verification.md). Service participants receive plaintext. |
| [Authentication Service, §4](https://www.rfc-editor.org/rfc/rfc9750.html#section-4) | Enrollment authority, signed directory, client checkpoint and manual fingerprint comparison together establish trust. Broker login uses separate NKeys. | First contact remains unverified. Compare fingerprints independently. A directory entry alone cannot establish human identity. |
| [Delivery Service, §5](https://www.rfc-editor.org/rfc/rfc9750.html#section-5) | KeyPackage reservation and Welcome relay use service logic. Operator NATS and JetStream distribute and retain messages. Clients coordinate commits. | Broker operators can observe routing and timing, delay delivery or lose retained data. A broker acknowledgment cannot establish membership agreement. |
| [Functional and operational requirements, §§6–7](https://www.rfc-editor.org/rfc/rfc9750.html#section-6) | Transactional outbox, restart, offline catch-up and explicit device removal. [Administrative recovery](encrypted-recovery.md) excludes MLS state. | Keep homes and keyrings separate. Authorization expiry and group removal occur separately. |
| [Privacy and security, §8](https://www.rfc-editor.org/rfc/rfc9750.html#section-8) | Local SQLCipher and Secret Service protect retained client state. TLS terminates at NATS. | Unlocked endpoints and plaintext exports require independent protection. Deleting a leaf cannot retract prior content. |

## OpenMLS API review

The [lockfile](../Cargo.lock) pins OpenMLS 0.9.0, Basic Credential,
RustCrypto and traits 0.6.0, with a [vendored SQLite provider](../vendor/openmls_sqlite_storage/)
at 0.3.0. The storage integration participates in local transactions.
This review covers callers and observable outcomes. It does not certify
upstream internals or equivalence of the vendored provider to upstream.

| Path | API and reviewed boundary |
| --- | --- |
| Identity | KeyPackage builder and KeyPackageIn validation use separate MLS signing and broker identities. BasicCredential is an application identifier. |
| Invitation | add_members produces a commit and Welcome. merge_pending_commit updates local state within the transaction that queues outgoing work. See MLS-R1. |
| Join | StagedWelcome checks group material. The application compares the sender credential and signature key with the expected inviter before into_group. [API reference](https://docs.rs/openmls/0.9.0/openmls/group/struct.StagedWelcome.html) |
| Durable data | create_message and process_message handle protected application bytes. EpochGrid handles content decoding and transcript persistence. [OpenMLS message guide](https://book.openmls.tech/user_manual/application_messages.html) |
| Membership | remove_members produces the local removal. Incoming commits pass process_message and local author checks before merge_staged_commit. |
| Ephemeral data | export_secret binds the application label and context to an epoch. The application supplies event encoding, encryption, signatures and replay handling. |

## Extensions and limits

| Choice | Classification | Compatibility consequence |
| --- | --- | --- |
| Private handshake policy, embedded ratchet tree, one suite and BasicCredential | Restricted MLS profile | A peer must support these choices. External joins, PSKs, reinitialization, branching and general proposal exchange are outside the supported workflow. |
| Postcard registration, group ID convention, Welcome envelope and NATS subjects | EpochGrid [wire protocol](protocol.md) | Extract the MLS payload before using an MLS decoder. Raw MLS clients lack the directory and routing protocol. |
| Versioned chat events, relations and legacy text | Application content inside PrivateMessage | A library can open the message without understanding its semantics. |
| [Typing](ephemeral-events.md) and [receipts](receipts.md) | Exporter-derived application envelope | These bytes are not MLS PrivateMessages. Live typing remains deferred. |
| Coordinator and broker authorization rules | Application policy | A valid MLS operation can still be refused. Membership and transport permissions have distinct lifetimes. |

## Functional evidence

On 2026-12-23 the ten cases below each passed individually in a disposable
keyring. The [inventory](../scripts/ci/adversarial-cases.json) maps IDs to
exact Rust tests. CI checks presence and enabled status before unit execution.

| Case | Observation |
| --- | --- |
| AQ-MLS-01 | Durable message authentication, replay handling and restart |
| AQ-MLS-02 | Stored identity, available private KeyPackage and registration binding |
| AQ-MLS-03 | Private Add commit, expected inviter, failed join rollback, retry and persisted membership |
| AQ-MLS-04 | Direct OpenMLS peer joins from the unwrapped Welcome, checks MLS 1.0 framing, suite, group ID and epoch, opens an EpochGrid message and sends a legacy text reply read by EpochGrid |
| AQ-MLS-05 | Third member commit, rollback, join epoch floor and restart |
| AQ-MLS-06 | Exporter event handling across loss and restart alongside durable messages |
| AQ-MLS-07 | Policy, handshake and Welcome order, relay authentication and interrupted outbox restart |
| AQ-MLS-08 | Late creator commit refusal, successor coordination and leaf reuse |
| AQ-MLS-09 | At-cutoff historical commit, successor removal and blocking stale queued messages |
| AQ-MLS-10 | Refusal of unsupported signing identity rotation |

Case 04 uses two disposable homes with the same OpenMLS implementation,
EpochGrid credentials and provider. The peer bypasses normal join and chat
wrappers. It uses the application codec for the event body. This establishes
a same-library API round trip only. No other implementation, independent
test-vector suite, hosted broker or released binary participated in that test.

Run from the repository root with the [Linux development prerequisites](development.md).

```sh
python3 scripts/ci/test-runtime.py
./scripts/dev/verify.sh mls-profile
```

## Review decisions

### MLS-R1 — commit ordering and coordinator succession

The supported deployment uses one authority, a locked device home per
installation and a single active coordinator. The resolution rule is
prevention of concurrent authorized writers. Cloned live homes, multiple
authorities and independent offline writers are outside this decision.

1. [Creation and invitation](../crates/epochgrid-core/src/delivery.rs)
   require local coordinator authority for Add. A SQL transaction merges
   locally and queues policy, handshake and dependent Welcome. A local
   merge alone cannot establish group acceptance.
2. [Policy application](../crates/epochgrid-core/src/authorization.rs)
   serializes coordinator updates by generation and epoch. Exact retries
   preserve the accepted decision. The [dispatcher](../crates/epochgrid-core/src/authorization/delivery.rs)
   requires matching policy or successful application before proceeding.
3. The supported sender waits for the ordered CHAT acknowledgment before
   submitting the Welcome. On interruption the pending commit retains its
   original ID and bytes ahead of the relay. The relay checks current
   coordinator, epoch and recipient. AQ-MLS-07 models a restart after policy
   application. It checks the production pending-row selection.
4. For recipients the signed revocation cutoff is inclusive. AQ-MLS-09
   accepts the prior coordinator at the cutoff. AQ-MLS-08 rejects the next
   sequence from that coordinator. The lowest eligible remaining leaf
   coordinates the removal. Reusing an earlier leaf slot does not displace
   the successor. AQ-GROUP-01 covers policy generation and replay.

The client treats policy acceptance followed by confirmed CHAT placement
as the publication boundary. Policy binds the roster, not the exact MLS
commit bytes. If publication stalls, preserve the original home and resume
the outbox. Do not initiate an independent replacement from a restored copy.
This decision assumes a compliant coordinator and consistent authority
and stream ordering. It does not establish convergence across arbitrary
competing commits or automatic recovery of a revoked writer's unpublished
local changes. Keep strict [§14](https://www.rfc-editor.org/rfc/rfc9420.html#section-14)
claims out of release material.

### MLS-R2 — authentication of received membership

Dynamic clients cache the accepted signed, prefix-checked directory snapshot
in memory. [Trust checks](../crates/epochgrid-core/src/trust.rs) compare the
BasicCredential user/device, encoded credential and signing key against the
same registration. Join checks every staged member before installation.
Received commits check every added leaf before merge. Existing members retain
their bindings and the update path cannot replace the sender identity
(AQ-MLS-10). The coordinator also checks historical bindings at policy dispatch.
Discovery separately checks current package validity. Offline development
fixtures without a directory pin are outside the dynamic guarantee.

AQ-MLS-05 checks a mismatched key, incomplete snapshots at both boundaries,
successful retry after refresh and the full roster on all three restarted
devices. A missing record pauses processing. Refresh the directory and retry
the same join or sync. Persistent absence requires operator investigation.
A rejected audit clears the cached view. After restart obtain a fresh audit
before processing new membership. Existing homes receive no retroactive
certification. Continue independent fingerprint verification.

### MLS-R3 — retention policy

The [pinned OpenMLS configuration](https://docs.rs/openmls/0.9.0/openmls/group/struct.MlsGroupJoinConfig.html)
uses zero past message epochs, sender out-of-order tolerance 5 and maximum
forward distance 1000. The latter limits jumps, not the number of stored
keys. Retention is generation-based. There is no additional wall-clock
expiry during an idle epoch. Review these parameters on dependency changes.

AQ-MLS-05 reads the effective configuration on all three homes after restart.
A retained member rejects a previously unseen old-epoch message while
current traffic succeeds. AQ-MLS-01 covers replay. AQ-RECOVERY-02 covers
administrative restore without MLS state. These are functional observations.
The encrypted transcript and queued ciphertext can survive epoch changes.

Treat a whole-home snapshot, matching keyring, journal or device backup as
sensitive historical state. Keep them under operator retention controls.
Do not restore a copied home as a second writer. Follow [retirement](operator/retirement.md)
for disposal and [administrative recovery](encrypted-recovery.md) for supported
restores. Logical retirement cannot attest to physical overwriting of storage,
memory, snapshots or independently held copies.

### Post-alpha work

[TD-004 and TD-005](technical-debt.md#post-alpha-mls-work) track MLS-R4
and MLS-R5. Neither package replenishment nor cross-library interoperability
is included in the alpha claim.
