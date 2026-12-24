# Adversarial qualification

The frozen v2 hosted sample passed. The original planning notes below retain historical gaps.
This is the evidence register for [milestone 35](milestone-35-plan.md), not an
alpha-readiness or release decision. [Technical debt](technical-debt.md) owns
TD-001/002/003. No risk disposition or narrower support scope is accepted here.

## Alpha candidate coverage

The current inventory requires 57 unit cases including the [MLS profile](mls-profile.md). The alpha rehearsal at `286b32a` required 48. The frozen sample below used 38.
Run the same inventory gate on the candidate and retain the broker jobs for
native, extracted and container deployments. Compare [claim boundaries](threat-model.md#scope-and-evidence).

- AQ-GROUP-02 checks the expiry of the issued device grant and refusal of a
  fresh request. AQ-GROUP-03 reopens a revoked home before the membership
  commit arrives, checks that new traffic is inaccessible and requires a
  retained member to read that same traffic after catch-up. These checks
  do not measure the disconnect time on a live broker.
- AQ-DIRECTORY-02/03 require a failed comparison to leave first contact
  unverified and reject expired discovery material.
- AQ-OUTPUT-03 covers private error text. AQ-AUDIT-04 checks the actual issued
  token and synthetic handle against a completed export. Treat every export
  as sensitive even when those exact strings are absent.
- AQ-AUDIT-05/06/07 cover incomplete exports, reserve exhaustion and repair
  leases. AQ-RECOVERY-02/03 distinguish restored administrative control and
  retained trust decisions from unavailable messaging state.

## Evidence review on 2026-12-22

The original [engineering.3 publication run](https://github.com/epochgrid/epochgrid/actions/runs/50143721166)
at `6cad24b` recorded AQ-RUNTIME-01, AQ-OUTPUT-01 and AQ-WORKER-01 in
each of twelve successful broker jobs (native, bundle and image across both
authorization modes and both replica counts). [PR 55](https://github.com/epochgrid/epochgrid/actions/runs/50542385725)
also exercised the subsequent M38 handoff checks. The PR head `0aed07f`
and merged `55716a8` have identical trees. The original publication did
not run the later handoff assertions or the expanded output test below.

On a working tree based on `55716a8`, ten exact local tests passed individually
under isolated Secret Service sessions with a 180-second watchdog per case.
The selection covered AQ-WORKER-02, AQ-GROUP-02, AQ-DIAGNOSTICS-01,
AQ-AUDIT-01/02, AQ-CONFIDENTIALITY-01/02, AQ-LEASE-03, AQ-TLS-01 and
AQ-OUTPUT-02. This was a focused check of existing controls. The frozen
five-run result below stays bound to its original revision.

## V2 qualification result

**Five of five first attempts passed** on Ubuntu 24.04 at protected main
`a5c3ff3e26f163b32900b8d0b8ac4e186e775b20`. All three frozen hashes below
matched. This revision includes the staged ACK repair, production policy
request path, client keyring isolation, compatibility checks and MPL-2.0.
The first set's failures remain in the record. No v1 or PR job counted.

| Attempt | Hosted run on 2026-12-17 UTC | UTC interval including queue | Result |
| --- | --- | --- | --- |
| 1 | [116](https://github.com/epochgrid/epochgrid/actions/runs/49971987888) | 03:59:08–04:10:06 | 13 native jobs passed |
| 2 | [117](https://github.com/epochgrid/epochgrid/actions/runs/49971990510) | 03:59:09–04:11:52 | 13 native jobs passed |
| 3 | [118](https://github.com/epochgrid/epochgrid/actions/runs/49971993559) | 03:59:11–04:10:10 | 13 native jobs passed |
| 4 | [119](https://github.com/epochgrid/epochgrid/actions/runs/49971997341) | 03:59:13–04:14:19 | 13 native jobs passed |
| 5 | [120](https://github.com/epochgrid/epochgrid/actions/runs/49972000847) | 03:59:14–04:13:15 | 26 full jobs passed |

The [retained records](archive/m35-v2-evidence.json) contain job IDs and
durations, bounded phase and NATS timings, 129 isolated core timings per run,
the aggregate gate, five bundle receipts, five image receipts and the image
role-boundary proof. Timings are seconds. All 28 applicable broker jobs
emitted all three required markers (84 total). Native jobs ran both modes
at R1/R3 on every attempt. The full run repeated them on both distributions.

- Candidate archive SHA-256 `5f824c1d527b77f7da7d4709956f8105530f2bdb99ee8c7248a7f7c269461393`
- Local image configuration ID `sha256:7ce4fdb89ecfa919acca58cfc4ca1fb3bc469807d99b66babe9ae3dde577a77d`
- Gate source SHA-256 `d4758d1a2f5c98c5c98a9faa85e4d804d5eb66183ec4cd98372b3b8591a410df`

### Disposition and handoff

The frozen hosted obligation for AQ-F01 and AQ-F03 passed. Retain short-lease
checks in required CI. AQ-F04's lock regression passed. For AQ-F02, independent
test keyrings and the revised readiness checks passed this sample. TD-003
still tracks shared-daemon crashes and the unconfirmed historical failover
cause. No additional exploratory campaign was run. This is bounded evidence,
not a statistical reliability estimate or a claim about future revisions.

Carry forward separate roles and keyrings, TLS, both broker modes, R1/R3,
the 38-case inventory and the supported CLI/TUI path. Dynamic attachments
and live typing remain outside alpha. The ACK change repeats only a pending
confirmation after readmission. No wire, storage or grant format was changed
by that repair. The [M36 contract](compatibility.md) keeps fresh enrollment
as the initial release policy. Neither qualification artifact was published.

## Review against milestone 34

The plan remains viable. Milestone 34 supplies exact-byte bundle/image qualification,
source-bound native executables, bounded runners, qualification receipts and a
strict aggregate job gate. Reuse those mechanisms; signing and vulnerability scans
cannot qualify runtime behavior. The [engineering.2 run](https://github.com/epochgrid/epochgrid/actions/runs/49672204618)
verified distribution at `5215927`. Its reports predate AQ-RUNTIME-01 and
cannot establish that check or count toward the prospective sample.

## Frozen acceptance manifest v2

Use the protected main merge of the M35 acknowledgement repair for all five runs.
Resolve its full SHA once before dispatch and retain it in the run records.
CI checks the supplied revision, branch and first attempt. Dispatch
`gh workflow run ci.yaml --ref main -f revision="$SHA" -f sample=native`
four times and once with `sample=full`. Each has a fresh hosted Ubuntu 24.04
x86-64 build with Cargo download caching disabled. The full run also requires
all five bundle and image suites and the image boundary proof. Native-only
runs omit those dependent artifact jobs by design. PRs and release callers
retain full qualification. Any required failure invalidates the sample.
Record failed sets, investigate and revise before starting another set.

The [workflow](../.github/workflows/ci.yaml) defines the exact commands and
job deadlines. Every run requires build (harness, formatting, warnings-denied
Clippy, locked build and doctests), unit, secrets, all four NATS partitions,
smoke including dynamic join and TUI, and all four BYO cases below.
See [phase budgets](ci-strategy.md). Use Rust 1.98.1 and NATS 2.14.5.
Record elapsed times by hosted job, bounded phase, individual live NATS and
isolated core cases. Shared libtest executables have process-level budgets.
The sample target is five first-attempt passes, with no replacement runs.
Ordinary PR checks and historical local runs do not count.

SHA-256 inputs including inline seeds and starting corpora

- Unit inventory `4b35af7df1518dd962475029147d4d011c379195979ea4d760325b0ebc60a0c4`
- Wire source `21c8645b8810faf94d46bcd4930609d1c608e38b072e754b2ba6859ca0897d31`
- IPC source `de71fbb0544bd25f05306adc53c6d068219fbd12f6234373b910e19dcec6b3fc`

### Retained v1 sample failure

All five attempts at `468b4cef28e5c4f256f21b94e898b14c53252521` used
the v1 inventory (37 cases). The dynamic test failed in two native runs,
[grant response timeout](https://github.com/epochgrid/epochgrid/actions/runs/49686849011/job/153052403032)
and [Welcome confirmation timeout](https://github.com/epochgrid/epochgrid/actions/runs/49686852906/job/153052427779).
Runs 49686856786, 49686860974 and 49686863917 passed. No run counts toward v2.

The fixture bypassed the production signed policy request helper. Use it for
the same signed bytes, retaining rejection and generation assertions. A lease
change can also strand an ACK inbox after durable staging. AQ-LEASE-03 requires
at most one repeat of the same explicit ACK on observed readmission, preserving
a ready denial and surfacing a failed second confirmation. Never repeat local
Welcome acceptance or message staging as part of that retry. The original logs
show the timed-out operations but do not prove their transport-level cause.
Repeat every gate because the implementation and package licensing changed.

## Alpha acceptance boundary

The [plan's bounded acceptance rules](milestone-35-plan.md#bounded-alpha-acceptance)
own the stopping criterion. Qualify named invariants with representative hostile
inputs and recovery schedules. Do not promise all-scenario resistance or make every
possible test expansion an alpha gate. The 38 unit cases remain required but are
not the final acceptance manifest; inventory the required gaps before freezing it.

| Work class | Alpha obligation | Stopping rule |
| --- | --- | --- |
| Trust boundaries | Named positive/negative and state-invariant cases for each matrix boundary; known security findings resolved | All required IDs pass; no unresolved reachable violation of a mandatory security invariant |
| Mode/topology differences | Four BYO modes; repeat attacks only where authorization/topology/isolation changes behavior | Recorded tests cover each distinct behavior; shared coverage has an equivalence rationale |
| Recovery | Representative pre-commit, committed/lost-response and restart schedules; named R3 quorum loss | Required schedules preserve grants, ratchets and accepted durable work; no exhaustive timing permutations |
| Parser testing | Deterministic edge/semantic tests for all inventoried families; wire and IPC seeded campaigns | Fixed seed, at most 4,096 mutations per target, 180s watchdog each, declared input and process memory limits; exhaustion cannot pass |
| Additional exploration | Up to two engineer-hours on concrete hypotheses after coverage mapping | Record work and findings; unexplored hypotheses become follow-up items, not automatic gates |
| Reliability/artifacts | Proposed five cold native runs with four BYO modes and selected faults; one complete final bundle/image qualification | Reviewed sample and exact-byte gates pass; no claim of statistical availability or security assurance |

A demonstrated reachable weakness, failed invariant or changed support boundary
can expand required coverage. Optional work becoming inconvenient is not grounds
to reclassify a known defect. Timeboxing discovery never waives security findings,
TD-002's restoration criteria or failed required cases. Future alpha reports need
reproduction, disposition and regression coverage; unknown risks remain limitations.

## Required deterministic cases

The executable inventory is [adversarial-cases.json](../scripts/ci/adversarial-cases.json).
It maps each stable ID to an exact libtest name. Build first with
`./scripts/dev/verify.sh build`. Reproduce any row with
`./scripts/dev/verify.sh adversarial ID`, replacing `ID` with its first column.
Each invocation has a 180-second process-group watchdog and temporary test state.
The two parser campaigns run without a keyring under a hard 512 MiB address-space
limit (`RLIMIT_AS`) and disabled core dumps. Other cases use disposable keyrings. Missing binaries, renamed cases and ignored
required cases fail before execution. The ordinary `verify.sh unit` gate checks
the same inventory and executes these tests once alongside retained regressions
(the two campaigns run in separate resource-limited processes within that gate);
there is no duplicate milestone-specific CI test suite.

These cases are topology-independent: their registry/database/parser/IPC invariants
apply to configuration and operator-JWT mode at R1/R3, but do not establish broker
integration in any of those four modes. Expected rejection is a passing assertion;
an assertion failure, timeout or fixture failure is not an expected rejection.

| ID | Actor, precondition and injection | Observable invariant and recovery |
| --- | --- | --- |
| AQ-ENROLL-01 | Enrollment client; valid invite and device; substitute binding, reuse token, disable/revoke identity | No unauthorized admission; exact retries retain binding; revocation survives restart |
| AQ-ENROLL-02 | Two clients with distinct signed registrations; barrier releases two registry connections against one token | Exactly one durable device; loser cannot redeem/admit; winner exact retry works after reopen and still requires activation |
| AQ-GROUP-01 | Admitted member; signed group policy; replay/conflict/remove/revoke | Policy generations and membership cannot broaden; persisted policy survives restart |
| AQ-DIRECTORY-01 | Directory substitute; trusted checkpoint; alter signer, prefix or signature | Reject rollback/tampering; do not accept an untrusted checkpoint |
| AQ-MLS-01 | Ciphertext sender; established MLS state; tamper/replay and reopen | Authentication and duplicate handling preserve ratchet/transcript behavior |
| AQ-TLS-01 | Misconfigured operator; transport options; malformed/insecure settings | Fail closed without insecure fallback |
| AQ-IPC-01 | Compromised worker after real Ready handshake; unknown operation, version, forged response/readiness, extra field, forbidden subject or malformed JSON | Session fails, readiness clears, no request reaches authority queue |
| AQ-IPC-02 | Compromised worker after Ready; send length and one payload byte, leave socket open | Five-second read deadline closes readiness without forwarding; six-second outer assertion deadline |
| AQ-IPC-03 | Compromised worker; replay sequence after Ready | Reject replay and clear readiness |
| AQ-IPC-04 | Worker with outstanding request; disconnect before response | Session/lease invalidated; late completion cannot be accepted |
| AQ-STATE-01 | Local corruption or wrong role/key metadata; established encrypted DB | Reject without resetting or modifying accepted state |
| AQ-CAPACITY-01 | Capacity exhaustion; pending bytes and SQLite full injection | Preserve accepted state and recovery reserve; explicit rejection |
| AQ-AUDIT-01 | Storage failure during activation/policy/revocation | Atomic state/audit behavior; no unaudited grant broadening |
| AQ-AUDIT-02 | Interrupted effect recording; reopen registry and flood denials | Pending evidence survives restart; denial storage stays bounded |
| AQ-WORKER-02 | Bound worker requests broader claims | Worker permissions remain separate from authority grants |
| AQ-ENROLL-03/04 | Invalid encrypted claims and tampered enrollment | Check key and server binding, denial and restricted enrollment grants |
| AQ-GROUP-02 | Policy or revocation changes at reconnect | Enforce exact grants and reject revoked access |
| AQ-CONFIDENTIALITY-02 | Stopped identity and registry files | Scan for known private signer and transcript bytes |
| AQ-OUTPUT-02 | Terminal escape injection | Remove escape control in TUI display text |
| AQ-AUDIT-03 | Competing WAL writer during admission | Serialize before reading the audit sequence, commit both events exactly once and reject persistent contention without partial evidence |
| AQ-DIAGNOSTICS-01 | Status requester; slow/unauthorized reader and status traffic | Private bounded reports; status never renews worker lease |
| AQ-CONFIDENTIALITY-01 | Stopped-file observer; synthetic markers in encrypted pages/WAL/journal | No plaintext markers; independent keys and restart behavior preserved |
| AQ-RECOVERY-01 | Process crash at existing test-only barriers | Invitation, ratchets, transcript and device lock recover without stale-state rollback |
| AQ-LOCK-01 | Unrelated child paused between fork and exec during credential provisioning; success and lost-response paths | Completed operation releases its lock before child exec; real contention rejects; exact retry keeps one protected key |
| AQ-LOCK-02 | Forked child drops a copied lock guard; another acquisition fails while parent owns lock | Child and failed acquisition cannot unlock a live parent; parent drop permits reacquisition |
| AQ-PARSER-01 | Unauthenticated wire bytes; truncation, trailing bytes, overlong lengths, size limits and seeded mutations | No panic; malformed boundaries rejected; accepted syntax round-trips; no storage involved |
| AQ-PARSER-02 | Compromised worker; 4,096 seeded JSON/payload-length mutations through the real Unix socket reader, prefix EOF and maximum valid frame | Framing/version checks hold; decoded semantics match bounded input; errors/panics/resource exhaustion fail the campaign; session authorization remains covered by AQ-IPC cases |
| AQ-APPLICATION-01 | Message sender; malformed relationship envelope, version, trailing bytes, oversized content and invalid IDs | Reject invalid application encoding and content before sending |
| AQ-ATTACHMENT-01 | Attachment sender; tamper, truncate, wrong group, expiry, hostile filename/MIME and limits | Reject unauthenticated or unsafe attachment; no key disclosure in rendering |
| AQ-ATTACHMENT-02 | Storage failure while indexing authenticated attachment | Roll back ratchet/index together, retry once, preserve index across restart |
| AQ-IMPORT-01 | Recovery import; altered header/tag, truncation, trailing bytes, oversized package and invalid secret | Reject before authenticated archive can be restored |
| AQ-IMPORT-02 | Restore into existing identity or injected transaction failure | Existing identity/group unchanged; partial restore rolls back and can be retried |
| AQ-CONFIG-01 | Operator deployment manifest; duplicate/unknown fields, versions and invalid replicas | Strict rejection; parser has no mutation side effects |
| AQ-REPORT-01 | Diagnostic peer; oversized, unknown-version/role or malformed report | Reject incompatible report; counters saturate without overflow |

The new concurrent-redemption and IPC tests assert state/authorization consequences,
not just process survival. They introduce no production fault hooks or wire changes.

## Deployment and fault coverage still required

Retain the existing integration commands, each after `verify.sh build`:

| Scope | Exact command | Budget and existing evidence boundary |
| --- | --- | --- |
| Configuration R1 | `./scripts/dev/verify.sh byo-nats configuration_standalone` | 260s case; production TLS, operator resources and separate UID fixture |
| Configuration R3 | `./scripts/dev/verify.sh byo-nats configuration_cluster` | 260s case; includes broker failover, not backend HA |
| Operator JWT R1 | `./scripts/dev/verify.sh byo-nats operator_jwt_standalone` | 260s case; account/resource and role separation assertions |
| Operator JWT R3 | `./scripts/dev/verify.sh byo-nats operator_jwt_cluster` | 260s case; retained failover-readiness failure remains TD-003 |
| AQ-LEASE-01/02 | `./scripts/dev/verify.sh adversarial AQ-LEASE-01` and `AQ-LEASE-02` | First INFO reply lost across admission and ready denial at reconnect. Recover within the original send deadline or return the denial. Required unit checks |
| Short leases, development fixture | `./scripts/dev/verify.sh nats-dynamic` | 120s download + 180s execution; admission/isolation/revocation/expiry, required again |
| Short leases, interactive client | `./scripts/dev/verify.sh dynamic-tui` | 180s execution; join, bidirectional send, offline history and ciphertext-only storage; required again |
| AQ-DELIVERY-01: lost publish confirmation | `./scripts/dev/verify.sh nats-security AQ-DELIVERY-01` | 180s case; reuses `resume_pending_invitation_and_ambiguous_publish`: publish before local sent marker, restart after broker dedup expiry, byte-identical resend and single transcript effect |
| AQ-DELIVERY-02: lost ACK | `./scripts/dev/verify.sh nats-security AQ-DELIVERY-02` | 180s case; reuses `durable_history_offline_ack_recovery_and_server_restart`: durable staging before deliberately omitted ACK, reopen/redelivery, no duplicate decryption and no pending ACK |
| Locked/unavailable Secret Service | `./scripts/dev/verify.sh secrets` | Independently bounded 30/60/120s cases; actual keyring boundary |
| AQ-TLS-02: production TLS trust | `./scripts/dev/verify.sh nats-security AQ-TLS-02` | Existing production TLS case with explicit expiry and discovered-peer alerts, CA/name checks, rotation and TLS-first restart. The workflow has a 120s inner deadline |

### AQ-RUNTIME-01 — consumed invitation replay

Each of the four BYO commands above invokes the selected client again
with Alice's spent invitation on a fresh home and second device. Require
a nonzero exit, a distinct key, an explicit TLS broker authorization denial
for the replay pair, no new registration or authorization, and continued
original-key access and retry eligibility. Check captured CLI output and
the service log at that point for the exact token. The subsequent exchange
checks live access. A timeout alone cannot satisfy the broker assertion.

Run this same assertion through the extracted bundle and image matrices.
Look for `AQ-RUNTIME-01 passed` and require the enclosing case to pass.
Pair with AQ-ENROLL-01/02 for native state and concurrent redemption.
The existing worker shutdown and role isolation checks remain required.
This token check does not cover other sensitive values or broker storage.

### AQ-OUTPUT-01 and AQ-WORKER-01

All twelve BYO combinations must also report both markers and pass the
enclosing case. For the first send, inspect every newly retained CHAT
sequence including payload, subject, header names and values. Require at
least one publication. The original check searched for known plaintext and
Alice's disposable seed and inspected a reserialized authority report.

The expanded check includes both disposable device seeds and compares
both raw and normalized authority status after the first send and after revocation.
Check authority and broker logs after the send, before resetting the authority
log on restart and after scoped retirement while the brokers are still running.
Require Bob to decrypt the selected message. Emit the pass marker only after
the last log check. On failure withhold raw log tails from CI. This coverage
excludes arbitrary worker output, other streams and later shutdown output.
The local detector regression includes synthetic matches inside binary data
and requires a fixed error without the matched bytes.

AQ-CONFIDENTIALITY-01/02 cover database, WAL and stopped files separately. Exact byte comparisons
cannot detect every transformed disclosure.

The worker runs as a separate UID. Require denied authority file and keyring
probes, explicit subject-specific broker permission errors, status isolation,
lease closure on stop, denial of Alice while unavailable, authority survival,
restart and online validation. AQ-WORKER-02 and AQ-IPC-01–04 cover signing
scope and hostile local frames independently of broker topology. Reuse the
image boundary proof for actual container mounts and credentials. These
checks do not claim protection after compromise of the authority or host.

AQ-TLS-02 and AQ-DELIVERY-01/02 are required by retained-NATS discovery. Removing
any case fails the partition check. Each executes once in the ordinary NATS gate.
The two delivery fixtures establish local persistence/replay invariants; they do
not establish production dynamic admission across modes. The four BYO cases cover
that different boundary and already include bounded 512-request pressure, explicit
loss/rejection, broker CHAT/KV quota exhaustion, accepted-history preservation and
operator-controlled recovery. No duplicate flood/quota suite is required.

The matrix above maps reusable coverage, not complete milestone acceptance. Bound
the remaining required work as follows; existing cases can close a gap when their
assertions and recorded evidence establish it.

| Required gap | Sufficient alpha evidence | Additional depth deferred by default |
| --- | --- | --- |
| R3 quorum loss/restoration | Implemented in both existing R3 BYO cases: stop two nodes, authenticate to the survivor, require bounded publish failure, restore quorum, flush retained work and check exactly one transcript entry | Every node/route failure ordering and long network-chaos soak |
| Publish/ACK response loss | Mapped to AQ-DELIVERY-01/02 above; retain exact-case evidence on the candidate | Exhaustive timing offsets and simultaneous unrelated faults |
| Short leases | Named join/send/catch-up/revocation assertions and TD-002 investigation/restoration or reviewed enforceable scope decision | Every TTL and reconnect schedule |
| TLS trust | AQ-TLS-02 exercises the production connector against expired and discovered untrusted endpoints. Retain candidate evidence alongside CA/name/rotation cases | Every certificate extension, CA product or rotation ordering |
| Quota/overload | Already implemented in all four BYO cases as described above; retain candidate evidence | Load-to-destruction benchmarking and every quota combination |
| Sensitive output | Fixed synthetic markers checked in broker payload/header/subject, service logs, encrypted DB/WAL/stopped files and captured diagnostics; terminal-control regression | Every output string, encoding transformation or side channel |
| Shipped runtime | A named hostile enrollment/request case and worker/role-boundary case through exact bundle/image entry points, with matched native semantic regressions | Repeating all topology-independent unit cases through packaged binaries |

Existing process-crash tests are not physical power-loss proof. Do not infer one
matrix row's four-mode coverage from a topology-independent test. The final
manifest must name the cases that close these gaps before sampling starts.

## Parser campaign

AQ-PARSER-01 uses an in-tree xorshift64 generator (seed `0x3520261112`), 4,096
mutations and five fixed starting inputs in `wire.rs`. Inputs are at most 131,072
bytes, with oversize rejection checked separately; mutated inputs are below 300
bytes. Engine/toolchain: ordinary Rust libtest, pinned workspace Rust 1.98.1.
AQ-PARSER-02 uses seed `0x3520261113`, 4,096 mutations and five JSON seeds.
Its largest payload is the 524,288-byte valid-frame boundary fixture; announced
lengths include `u32::MAX` and are rejected before payload allocation. Each campaign
has its own 180s watchdog and 512 MiB address-space limit. This is a per-process
virtual-memory ceiling, not a measured RSS bound or a system-wide memory guarantee.
Panic, allocation failure and deadline exhaustion fail; exceptions are not swallowed.
The limiter's regression deliberately exceeds a 64 MiB test budget and verifies
nonzero failure. Campaigns are excluded from the ordinary unit process only to run
once in their dedicated bounded processes; they remain mandatory in the same gate.
Successful syntax parsing is not authenticated admission. The local evidence
records source/corpus identity and duration; this small campaign is not a proof of
allocation safety or vulnerability absence.

Reachable parser inventory and coverage priorities. A separate mutation campaign
is not mandatory for every family; existing deterministic tests must still be
checked for their claimed boundary and state assertions.

| Parser | Current regressions | Required gap or optional follow-up |
| --- | --- | --- |
| Public postcard wire | AQ-PARSER-01 with memory/deadline enforcement | Optional: wider Body corpus and allocation profiling |
| Signed registrations/policies/checkpoints | AQ-ENROLL/GROUP/DIRECTORY; auth-callout negative claims | Required: verify mapping of negative semantic/state assertions; optional: seeded signed-record mutations |
| MLS/application/attachment envelopes | AQ-MLS-01, AQ-APPLICATION-01, AQ-ATTACHMENT-01/02 | Optional: additional seeded corpus |
| IPC JSON frames | AQ-PARSER-02 and AQ-IPC-01/02/03; existing oversize test | Optional: additional seeds |
| Configuration JSON | AQ-CONFIG-01; retained strict capacity/TLS tests | Operator-owned config file size is not a remote-frame guarantee; optional: combined mutation campaign |
| Recovery imports | AQ-IMPORT-01/02; authenticated import has no storage access until validated restore | Optional: seeded encrypted-import corpus |
| Machine reports | AQ-REPORT-01; retained release manifest/evidence negative fixtures | Optional: mutation corpus for every reader |

No additional parser exploration has been performed under the two-hour allocation.
Both parser campaigns passed locally under the declared budgets. See the v2 result above for the subsequent hosted sample.

## Findings before the v2 sample

| Finding | Severity / affected scope | Reproduction and evidence | Fix or mitigation, regression and disposition |
| --- | --- | --- | --- |
| AQ-F01 / TD-002 | Unresolved reliability/authorization coverage; intended dynamic scope blocked | Exact dynamic commands above; historical failures in [TD-002](technical-debt.md#td-002--dynamic-authorization-live-checks-deferred-during-mvp-work); two local passes do not reproduce cause | Instrument/reproduce exact failing operation, fix, then satisfy cold-run restoration criteria. Open; no scope exclusion or risk acceptance |
| AQ-F02 / TD-003 | Unresolved fixture/reliability; qualification evidence | Milestone 34 keyring failure and milestone 33 failover-readiness timeout retained in [TD-003](technical-debt.md#td-003--test-and-ci-reliability-post-mvp-delivery-focus) | Diagnose retained failures and run agreed cold sample. Open; no added skips |
| AQ-F04 / TD-003 | Initialization-lock lifetime defect; local native qualification | Original unit run: 115 core passed, one failed with `credential initialization already in progress`. Deterministic fork/exec barrier reproduces that error before the fix | Explicit owner-process unlock across all production locks; AQ-LOCK-01/02 required. See [repair evidence](archive/td-003-lock-validation.md). Broader TD-003 and hosted validation remain open; no retries, skips or serialized unit workaround |
| AQ-F03 | Required coverage gaps; all intended configurations | Required gap tables above; the optional follow-up column is not a gate | Close named required gaps, freeze acceptance manifest and retain shipped-byte evidence. Open; broader exploration stays in the backlog unless a concrete finding changes its priority |

No demonstrated new privilege escalation, confidentiality loss or durable-state
corruption has been dispositioned. Any such finding blocks its reachable supported
scope until fixed or explicitly reviewed and safely isolated. Baseline encryption,
TLS and authority/worker separation remain mandatory. TD-001 typing stays deferred.

## Handoff and evidence

See [local implementation evidence](archive/milestone-35-local-validation.md) for
the initial attempts and [bounded coverage evidence](archive/milestone-35-bounded-validation.md)
for the resource-limited campaigns, R3 quorum and delivery tests and retained
credential-lock failure. Both include failures before tests started. `run-bounded.py` distinguishes
watchdog timeout and cancellation from command failure; diagnosis must classify
command failures as assertion, operation timeout or setup failures from sanitized
evidence. No automatic retry is added. Runner cancellation without a receipt is a
missing required result, never success.

The existing CI `tests` job now requires the deterministic inventory through its
unit gate, so the existing milestone 34 aggregate gate also requires these cases.
Historical TD-002 exclusions remain visible; this does not turn ordinary green CI into full
milestone 35 qualification. The v2 record above supersedes the earlier pending hosted checks.

Milestone 36 can reuse the inventory and seed corpus. This change alters no wire,
configuration or storage semantics. Supported scope is still proposed, not reviewed:
Ubuntu 24.04 x86-64, Secret Service, SQLCipher, separate authority/worker UIDs, local
peer-authenticated IPC, verified TLS, operator-owned NATS configuration/JWT R1/R3.
No feature exclusion has been used to waive a reachable failing path.

## Revoked admission after restart, 2026-12-23

[PR 58 first receiver-check run](https://github.com/epochgrid/epochgrid/actions/runs/51404682744/job/158835753255)
failed at the post-restart assertion that connecting Bob must return an
immediate error. The log establishes that a client handle was returned.
It does not record whether admission completed. The locked async-nats 0.50
connector reads one server operation after CONNECT and PING and can return
a handle on INFO. The original event sequence is unknown.

The [dynamic workflow](../crates/epochgrid-service/tests/auth_callout/mod.rs)
now requires an explicit authorization violation on both fresh connections
after revocation and restart. A returned handle requires the server error
within eight seconds. Disconnect, generic failure and silence fail the test.
Reconnect delay exceeds the observation window. The focused local run passed.
Keep the original observation separate from subsequent runs.
