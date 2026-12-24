# Open technical debt

This register owns the named technical limitations, failure evidence and
restoration criteria. Other release work is tracked in the [roadmap](milestones.md).
Historical failures remain evidence; they are not erased by later passing reruns.

---

## Summary of Open Technical Debt Items

| ID | Status | Category | Impact |
|----|--------|----------|--------|
| TD-001 | Deferred | UI Reliability | Live typing indicators unreliable; disabled by default |
| TD-002 | Hosted sample passed | CI/Authorization | Retain required short-lease checks and prior failures |
| TD-003 | In progress | CI Reliability | Cold sample passed. Shared-daemon reliability and historical cause remain open |
| TD-004 | Post-alpha | MLS-R4 | Single initial KeyPackage without automated replenishment |
| TD-005 | Post-alpha | MLS-R5 | Independent MLS interoperability unverified |

**Status reviewed** on 2026-12-17 UTC. The [M35 sample](adversarial-qualification.md#v2-qualification-result)
passed 5/5, including dynamic authorization, join, bidirectional chat, offline
history and revocation. Earlier pending-sample notes below are historical.
Short-lease checks remain required. The shared daemon finding remains open.
TD-003 updated 2026-11-12 for the bounded milestone 35 repair below.
See the [roadmap](milestones.md) for delivery scope. Evidence dates below identify
the revisions investigated; historical timings are not current test budgets.

---

## TD-001 — Live typing indicators (deferred until after alpha milestones)

### Description
Local TUI use does not reliably display another participant's typing activity. The typing smoke assertion also failed intermittently in CI. Adjusting the probe cadence did not establish that the user-facing feature works reliably. The exact runtime cause remains unresolved; synchronization delays and dropped transient activity are candidates, not a confirmed diagnosis.

### Current State
By explicit project decision, live typing start/stop assertions are **disabled by default** in all TUI smoke modes. Each run prints a skip notice:

```text
SKIP TD-001: live typing assertions disabled; see docs/technical-debt.md
```

Messaging, receipts, attachments, service participation and the other TUI assertions remain enabled. Encrypted ephemeral transport, tamper/replay protection, non-durability, expiry and probe unit tests remain enabled. Runtime behavior is unchanged; users should not rely on typing indicators. A green CI result does not certify this feature.

### Investigation Path
For investigation only, opt in with a bounded run:

```bash
./scripts/dev/verify.sh build
./scripts/dev/download-nats.sh
NATS_SERVER="$PWD/.dev/nats-image/nats-server" scripts/dev/with-test-keyring.sh \
  python3 scripts/dev/run-bounded.py 180 python3 scripts/dev/tui-smoke.py --check-typing
```

### Fix Criteria
After the alpha release milestones, either:
1. Fix and validate sustained real-user Alice/Bob typing under synchronization/reconnect load, then restore default live coverage; **or**
2. Remove the typing UI feature entirely.

Do **not** close this debt solely because a timing-sensitive smoke test passes once.

### Locations (References)
- `docs/ephemeral-events.md`: Live typing assertions disabled by default
- `docs/milestones.md`, `docs/development.md`: TD-001 status documented
- `SECURITY.md`, `docs/ephemeral-events.md`: Typing UI limitations
- `scripts/dev/tui-smoke.py`: Check-typing flag with skip notice

---

## TD-002 — Dynamic authorization live checks (deferred during MVP work)

### Description
The full short-lease Auth Callout integration and dynamic TUI messaging cases
are required again. This restores coverage while reliability remains under review.

The [0855106 rehearsal](https://github.com/epochgrid/epochgrid/actions/runs/49459621244/job/152255051998)
failed after 37.732 seconds waiting for the invitation notice. Both clients
reported network timeouts. The Ubuntu 24.04 development fixture separately
failed Bob-to-Alice delivery with a preserved draft during consumer INFO.
Neither result establishes a common cause.

A three-second pre-send deadline could cancel a five-second request before
recovery. The first attempt now observes a successful new NATS connection
while waiting. Only consumer reads and existing idempotent operations may
repeat once. Ready rejections take priority. The original timeout, membership,
filter, revocation and draft checks still apply. AQ-LEASE-01 and AQ-LEASE-02
cover the pending response and concurrent rejection cases.

### Evidence Inspected (2026-10-18 to 2026-10-20)

#### Run #35457276144
- **Issue**: The dynamic Auth Callout case returned `timed out`
- **Context**: 16 other cases passed
- **Analysis**: Operation timeout, not the suite watchdog. The prior consumer INFO retry did not resolve all subsequent failures
- **Link**: <https://github.com/epochgrid/epochgrid/actions/runs/35457276144>

#### Run #35459239811
- **Issue**: Dynamic TUI failed waiting for `dynamic join`
- **Related**: Run #35459237965 also failed at `Bob to Alice` with `sync before send timed out; retry after reconnect: deadline has elapsed`
- **Link**: <https://github.com/epochgrid/epochgrid/actions/runs/35459239811>

#### Run #35946618543
- **Issue**: The later pending-join fix still failed at `Bob to Alice` with the same send/sync error
- **Status**: Formatting, Clippy, unit, build, NATS, Compose and static TUI steps passed
- **Link**: <https://github.com/epochgrid/epochgrid/actions/runs/35946618543>

#### Run #35946616747
- **Issue**: Exit 124 at the NATS suite's 360-second deadline while the final verified directory case was running
- **Analysis**: No preceding case failed; the dynamic case alone took roughly 90 seconds. Earlier successful suites spent about 329 seconds in tests plus 23 seconds compiling, leaving only about eight seconds of margin
- **Link**: <https://github.com/epochgrid/epochgrid/actions/runs/35946616747>

### Confirmed Failure Boundary
Dynamic join/send synchronization under short Auth Callout leases (three seconds in the integration case, six in the TUI). The precise remaining runtime race is unresolved; logs do not establish whether lease renewal, consumer recovery, or worker scheduling is responsible. Increasing the TUI assertion wait cannot send a draft already retained after an error.

### Investigation and Restoration
After building the workspace, run the short-lease checks explicitly (failures still return nonzero):

```bash
./scripts/dev/verify.sh nats-dynamic
./scripts/dev/verify.sh dynamic-tui
```

#### Work to Complete Before Closing This Debt
1. Instrument the exact failing admission/consumer/sync operation
2. Reproduce lease expiry during join and bidirectional send
3. Fix recovery without loosening authorization or revocation assertions
4. Demonstrate repeated cold CI runs covering short leases, reconnect, offline history and revocation
5. Retain the now-implemented separation of compilation and bounded execution when restoring coverage
6. Remove the NATS skip filter, restore dynamic TUI in both CI and the default verifier, and update these docs

The local gate and hosted native checks now include both cases. Bundle and
image smoke also run both dynamic TUI modes. Repeated hosted evidence is
required before closing this item.

### M35 local delivery evidence, 2026-12-16

Local development clients used NATS 2.14.5, disposable Secret Service sessions
and six-second leases. Both checks used the existing 180-second deadlines.
The observations describe terminal and database outcomes. They do not pinpoint
when a particular grant or confirmation completed.

| Check | Duration | Observation |
| --- | --- | --- |
| Initial timed chat | 32.470 s | Alice to Bob 6.912 s, Bob to Alice 9.464 s. Offline catch-up passed. |
| `verify.sh dynamic-tui` with final counts | 25.877 s | Alice to Bob 5.347 s, Bob to Alice 5.030 s. After shutdown both transcripts contained each of three test messages exactly once. |
| `verify.sh dynamic-join` | 17.786 s | Bob retained the join while offline, joined on reconnect and reopened the channel after restarting. |

The first run preceded the final count assertion. No operation was retried
to replace a failed result. None of these runs count toward the five hosted
attempts. The earlier grant and Welcome timeouts remain unresolved on hosted CI.

---

## TD-003 — Test and CI reliability (post-MVP delivery focus)

### M35 timing evidence, 2026-12-16

The bounded runner records watchdog expiry and cancellation only when the
runner observes those events. A child independently returning 124 or 130
retains its code and counts as a command failure. Dynamic terminal waits
record the operation, elapsed time, deadline and displayed connection states
in client launch order. Failure notices use fixed labels. A closed entry
remains visible after restart. A UI timeout is distinct from a dependency
timeout or the outer phase deadline. The sampled display can lag the network.

### Description
The broader reliability pass covers execution budgets, fixture synchronization,
disconnect/send behavior and failure diagnostics. The milestone 35 lock failure
is being addressed now as a bounded prerequisite to credible qualification.
This item adds no exclusions and does not change existing release gates or the
separate TD-001/TD-002 restoration requirements.

### Evidence Inspected (2026-10-20)

#### Milestone 25 PR #15 Analysis
Head `d24e69b53b82a3cf11245982ed98f4a790d3ce38`, has seven CI attempts across its push and pull-request runs.

- **Push run #39315384951**: Attempts 1, 2 and 5 show exit 124 at the verifier's 360-second NATS deadline. The preceding cases pass; the suite is still executing the live revocation case when killed. This is neither an individual assertion failure nor the workflow's nine-minute step limit. Compilation consumes about 25–26 seconds of the same budget
- **Push run #39315384951 attempt 3**: Passes all 16 retained NATS cases in 241.73 seconds
- **PR run attempt 2**: Passes in 254.72 seconds after 18.05 seconds compiling (after first failure)
- **PR run attempt 4**: Cancelled; log returns `BlobNotFound`. Cause unclassified

> The fixed combined budget is demonstrably unreliable across these executions; a passing rerun does not repair it.

#### Offline Encrypted Queue Test Failure
Push attempt 3:
- Fails the main TUI assertion `offline encrypted queue` after its 25-second wait, before the 180-second phase watchdog
- Alice's screen retains the unsent draft and reports `sync before send timed out; retry after reconnect`
- The harness kills/waits for the broker and immediately sends, without waiting for client disconnect detection
- `Action::Send` checks connection state and attempts a three-second membership sync when still connected; failure deliberately retains the draft instead of encrypting/persisting it
- This exposes a **disconnect/send timing race** and a mismatch between the test's unconditional queue expectation and the application's failure behavior

> A longer assertion wait cannot submit the retained draft. This static TUI case is distinct from quarantined TD-002.

### Progress through milestone 32

Shared native builds, independently bounded execution, sanitized timing reports,
and observable-disconnect TUI checks are implemented; see [CI](ci-strategy.md).
They address parts of the original plan, not the required reliability sample.
Milestone 32 also corrected differing-owner public NATS fixture permissions and
cold-cache metadata fetching. Its [archived handoff](archive/handoff-through-m32.md)
retains unexplained disposable-keyring failures and an admission rejection.

The [milestone 33 implementation record](archive/handoff-m33.md) preserves a native
JWT-cluster failover-readiness timeout, followed by a passing unchanged focused
rerun. PR #28 subsequently merged and hosted CI passed, but the root cause remains
unestablished; see the [roadmap](milestones.md).

### Milestone 34 local validation — 2026-11-11

The first full local verification attempt on `feature/milestone-34` (base
`85b04b2`, uncommitted release tooling, workspace `0.1.0-engineering.1`) failed in
`unit-epochgrid_core`: 49 passed, 66 failed and three ignored. Failures reported
locked or unavailable disposable Secret Service access. A separate Ubuntu bundle
build was running during that attempt; concurrency is context, not an established
cause. The isolated, unchanged `verify.sh unit` diagnostic subsequently passed,
with local SQLCipher memlock warnings. The original full-run failure remains
unexplained and is not erased by that pass. No skip, retry or timeout change was
added. Subsequent retained native phases passed independently; these observations
do not close TD-003 or constitute a cold hosted qualification run.

### Milestone 35 lock-lifetime repair — 2026-11-12

Checkpoint `274005e` preserves the milestone 35 work before this investigation.
Branch `fix/td-003-credential-lock` addresses the initialization-lock failure
below. A deterministic fork/exec barrier reproduced a completed credential
operation retaining its lock through an unrelated child. Linux `flock` belongs to
the open file description: CLOEXEC does not close the child's descriptor until
exec, and closing the parent's descriptor alone need not release the lock.
This establishes a concrete defect with the observed error, though the original
untraced failure did not record the child responsible.

A shared guard explicitly unlocks on normal return and error in the acquiring
process. All eight production lock acquisitions use it. Nonblocking contention
still fails, and a copied guard in a forked child cannot unlock its live parent's
lock. AQ-LOCK-01 covers success, lost-response recovery and exact retry while the
child remains paused; AQ-LOCK-02 covers child drop and failed acquisition. The
first regression failed before the fix and passed afterward. Process termination
without destructors still relies on OS descriptor cleanup; this is not a general
promise of immediate release after arbitrary parent/child crashes.

The first fixed five-run local unit sample on Ubuntu 26.04 stopped on attempt
four: three gates passed, then GNOME Keyring 50.0-1 aborted (SIGABRT) and the core
gate failed with 40 passed / 78 failed. The lock regressions passed in that run.
The matching daemon crash reports missing Secret Service client/session state
and fatal NULL GVariant construction. D-Bus subsequently reactivated the daemon;
locked/unavailable errors followed. This diagnoses that attempt, not every
historical keyring failure. No daemon crash dump, environment or secret material
is committed. No retry, concurrency reduction or plaintext fallback was added.

See the [repair evidence](archive/td-003-lock-validation.md) for the separate
supported Ubuntu 24.04 sample and remaining limitations. Local container evidence
does not satisfy the cold hosted-run criterion below. TD-003 remains open for the
daemon compatibility finding, retained failover investigation and broader criteria.

### PR 44 static service startup

[Run 49975839486](https://github.com/epochgrid/epochgrid/actions/runs/49975839486/job/154047192365)
on the M36 branch lost the supervised GNOME Keyring owner (exit 133) during
the attachment fixture. This is separate from the completed M35 sample.
The static harness was launching a credential-backed CLI up to 30 times
while the service started. It now waits up to ten seconds for the current
process to flush its subscription and then runs one registration or lookup.
Earlier log output cannot satisfy restart readiness. Daemon loss still fails
the job. The same case passed locally in 14.71 seconds. The underlying daemon
crash mechanism remains unconfirmed and TD-003 stays open.

### PR 43 terminal fixture

The [initial Linux bundle smoke job](https://github.com/epochgrid/epochgrid/actions/runs/49961947643/job/154003109292)
lost its supervised GNOME Keyring owner with exit 133. Both clients exited
before the online check completed. The logs do not establish why the daemon
crashed. The dynamic terminal fixture now keeps the backend and both clients
on separate disposable buses with independent supervised daemons. Each
client reuses its session for enrollment, transcript reads and restart.
Both clients still start concurrently and daemon loss still fails the test.
Local dynamic chat passed in 25.125 seconds and offline join in 15.826 seconds.
Shared-daemon reliability remains open.

### December 15 disposable daemon evidence

On Ubuntu 26.04 the supervised daemon exited 134 (45 core passes and 74 failures).
Ubuntu 24.04 recorded exit 133 (48 passes and 71 failures). In an isolated
Ubuntu 24.04 diagnostic series a shared daemon emitted a fatal GLib GVariant
type error and exited 133. This identifies one failure mode. The original
hosted daemon's cause remains unknown. The core suite now discovers active
tests and assigns each its own disposable bus and daemon under the same
180-second watchdog. No failed case is retried. Preserve explicit concurrency
tests within each case and monitor the other shared suites separately.

The [PR 36 Linux operator-JWT standalone case](https://github.com/epochgrid/epochgrid/actions/runs/49578688339/job/152670299957)
recorded worker keyring owner loss with exit 133 during startup. Repeated
online validation could read credentials concurrently with the starting worker.
The fixture now waits for ready status over authenticated IPC before requiring
one successful online validation. A failed online check ends the test.
This avoids competing credential probes during startup. The daemon's exact
failure mechanism remains unconfirmed. Keep owner supervision enabled.

### December 14 post-merge rehearsal

The [hosted Ubuntu 24.04 unit job](https://github.com/epochgrid/epochgrid/actions/runs/49450466695/job/152224102243) on `a2da30d` recorded 41 core
passes and 78 failures. D-Bus reactivated Secret Service after a refused
control socket connection. Of the 78 errors, 76 reported a locked keyring,
one an unavailable service and one a denied or failed operation. The original
daemon exit status was unavailable. The cause remains unknown and the earlier
Ubuntu 26.04 finding does not establish it.

In a disposable Ubuntu 24.04 environment, killing the supervised test daemon
produced `owner_lost=1 daemon_exit=137` and changed an otherwise successful
command's result to 1. A failing command retained exit 42. Hosted validation
and root cause investigation remain open.

### Work and Completion Criteria

PR #31's 2026-11-12 hosted Linux bundle configuration-cluster case failed on
post-quorum-loss identity registration, while its native and image counterparts
passed. The [2026-11-13 local investigation](archive/pr-31-cluster-validation.md)
repairs a fixture readiness gap: recovery omitted the diagnostic device's
consumers and did not require a live R3 majority. Fixed-label service diagnostics
now identify the rejection stage/category. The unchanged local baseline passed;
the hosted failure's precise cause remains unproven and TD-003 stays open.

Milestone 35's local native gate on 2026-11-12 additionally failed
`auth_callout::tests::isolated_worker_cannot_gain_authority_grants` with
`credential initialization already in progress` / lock would block. The core
result was 115 passed, one failed, three ignored and one parser case partitioned
for subsequent resource-limited execution. The failure occurred before those
separate campaigns; their memory limit was not applied to the core unit process.
This is distinct from Secret Service reporting locked/unavailable in milestone 34.
Track the investigation as AQ-F04 in the
[qualification register](adversarial-qualification.md). No concurrency reduction,
retry or quarantine was added.
One bounded gate under syscall tracing passed all 153 top-level tests without
observing credential-lock EAGAIN. Tracing changes scheduling; this does not establish
a cause or fix. See the [retained follow-up](archive/milestone-35-bounded-validation.md).

1. **Measure the implemented build/execution separation**: Measure per-case and whole-job durations on cold runners, budget for observed variance, and split long phases where useful. Keep finite watchdogs and descendant cleanup; do not use blanket retries or additional skips to manufacture a green gate
2. **Retain the implemented offline-state wait and send-during-disconnect regression**: Extend coverage to sending during disconnect detection deterministically, with an explicit contract for retained drafts, user retry, persistence and exactly-once delivery. Preserve membership/revocation synchronization safety; do not bypass pre-send checks merely to satisfy the smoke assertion
3. **Audit fixed sleeps and timeouts**: Nested deadlines, readiness predicates and SQLCipher/Secret Service polling costs. Retain bounded, sanitized diagnostics identifying the case, operation, connection state and elapsed time at failure; distinguish assertion, operation timeout, phase watchdog and runner cancellation
4. **Validate repeated cold CI runs**: Inject disconnect/latency cases. Record first-attempt failure rates and duration distributions before/after changes, with an agreed sample size and reliability target. Close only with repeatable evidence and regression coverage for the identified race, not one green rerun

### Locations (References)
- `docs/milestones.md`: TD-003 mentioned in milestone planning
- `.github/workflows/ci.yaml`: Timing budget considerations

---

## Additional Technical Debt Notes

### Owning documents and implementation

Use [the roadmap](milestones.md) for release implications and [CI](ci-strategy.md)
for current budgets and artifact handling. Quarantine selection lives in
`scripts/ci/runtime.py` and `scripts/dev/verify.sh`; typing opt-in lives in
`scripts/dev/tui-smoke.py`. Avoid copied line numbers and dated test totals as
current references.

### Important Distinctions

**TD-002 vs TD-003**: These are distinct issues with different remediation paths:
- TD-002 specifically addresses the **dynamic Auth Callout lease timing race** (short leases causing failures)
- TD-003 more broadly covers **CI execution budget variance** including disconnect/send behavior, fixture synchronization, and failure diagnostics

The offline encrypted queue failure (TD-003 case #3 in PR #15) is **distinct from the dynamic messaging race** (TD-002). Do not merge these issues during resolution.

### Current coverage boundaries
- Default CI gate includes both TD-002 cases (`dynamic-tui` and `nats-dynamic`)
- TUI smoke prints skip notices for TD-001 typing checks by default
- TD-003 adds no exclusions; the milestone 35 lock repair is active while broader reliability work remains open
- A passing green CI result does not certify complete feature coverage for any TD item

---

## See Also
- [Milestone Status](milestones.md) — Timeline of alpha/MVP releases and debt tracking
- [Operator Guide: Auth Callout](operator/auth-callout.md) — Dynamic walkthrough and usage notes
- [CI execution](ci-strategy.md) — Implemented isolation, deadlines and remaining measurement work

## Post-alpha MLS work

### TD-004 — KeyPackage replenishment (MLS-R4)

The initial package is reserved for a group. Exact retries are supported.
New invitations can be blocked by exhaustion or expiry. Preserve one-use
semantics. Design authenticated replenishment, expiry and inventory reporting.
Close after demonstrating distinct packages for successive groups, concurrent
claims, interrupted retries, expired package replacement and restart without
reissuing a consumed package. See the [wire contract](protocol.md).

### TD-005 — Independent implementation exchange (MLS-R5)

[The direct peer test](mls-profile.md#functional-evidence) uses OpenMLS on
both sides. Select a separately implemented MLS 1.0 peer and record versions,
suite, credential, extension and framing choices. Require reproducible
KeyPackage exchange, join, bidirectional messages, Add and Remove transitions
and matched epoch observations. Publish sanitized fixtures and results,
including unsupported features. Distinguish MLS exchange from compatibility
with EpochGrid directory, NATS and application formats.
