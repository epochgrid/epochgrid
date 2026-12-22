# Working handoff

See the [alpha candidate checklist](docs/alpha-candidate.md) before dispatch.
Keep engineering.3 as the independent review target.

## Independent review follow-up

The independent AI review on guide revision `90dec92` reported incomplete
M37 and M38 acceptance despite passing latest worksheet observations.
IR-01 through IR-05 prompted changes to public verification, visible release
identifiers, JWT account setup, broker capacity checks and offline identity
comparison. The immutable engineering.3 release remains the test subject.
Use [the fresh review instructions](independent_review.md) for a new reviewer.
Preserve previous observations separately. Independent human review, retests
and remaining second-operator evidence are still required.

## Engineering.3 published and M38 started

[Engineering.3](https://github.com/epochgrid/epochgrid/releases/tag/v0.1.0-engineering.3)
is immutable at `6cad24b`. The [M38 record](docs/archive/m38-engineering-3.md)
covers distribution verification and the automated configuration/R1 restart.
The [R1 exercises](docs/archive/m38-operator-exercises.md) now cover OP-02
through OP-06 on both formats. [Broker handoff checks](docs/archive/m38-broker-handoff.md) passed
all eight engineering.3 combinations. Collect second-operator results and
retest affected steps after corrections. M37 review runs independently against engineering.3. Do not reuse
the engineering.2 worksheet. The [release maintenance record](docs/archive/release-maintenance-engineering-3.md)
covers the Node 24 action pins and engineering.3 rescan. Track existing
technical debt as post-alpha fixes or features.

## M37 first-run review

The [walkthrough](docs/operator/first-run.md) and
[worksheet](docs/milestone-37-plan.md#review-worksheet) cover both formats,
broker modes and replica counts. Independent review on verified artifacts
remains open. The [engineering.2 record](docs/archive/m37-engineering-2.md)
retains automated results for eight offline combinations, two live
configuration/R1 paths and both failed TUI attempts. Obtain independent
observations before closing M37.

Local development checks covered repeated initialization, client fingerprint
verification, join, restart and exactly-once display of the three test messages.
The TLS test needed the repository root for fixture discovery and a separate
worker UID. Direct Cargo invocation missed the helper and the host required
interactive sudo. The same harness passed in the isolated Ubuntu 24.04
qualification container. Preserve the existing worker isolation.

## M35 sample passed and M36 compatibility frozen

[Five hosted attempts](docs/adversarial-qualification.md#v2-qualification-result)
passed on `a5c3ff3`. Retain the v1 failure record. The
[M36 contract](docs/compatibility.md#m36-freeze-record)
selects fresh installations and unchanged restarts. Use
`./scripts/dev/verify.sh compatibility` for the focused suite. No new
release was published. Keep TD-003 shared-keyring limitations visible.

PR #44 merged as `ad98e41`. PR #45 recorded the freeze in `0876108`. Earlier
checkpoints below are historical.

## M36 resumed after PR #42

[PR #42](https://github.com/epochgrid/epochgrid/pull/42) merged at `26e2f43`.
[CI passed](https://github.com/epochgrid/epochgrid/actions/runs/49959827324).
The maintainer resumed M36 after that merge. The compatibility gate now
covers [status v1](docs/compatibility.md#status-report-v1). Remaining work
includes online reports, signed records, application fixtures and upgrade
evidence. M35 is still open. No new cold sample or release was dispatched.

## 2026-12-16 — M35 reliability resumed

M35 takes priority over the earlier M36 instruction below. See the
[local delivery record](docs/technical-debt.md#m35-local-delivery-evidence-2026-12-16).
Both short-lease terminal checks passed locally. No hosted sample was
started. TD-002 and TD-003 remain open. Continue ordinary reliability work.
If another Daybreak warning appears, stop M35 and transfer remaining items
to tracked debt per the maintainer. Preserve any unmet release criteria.

## 2026-12-16 — earlier M36 checkpoint

Keep M35 adversarial qualification deferred. Use `./scripts/dev/verify.sh compatibility`
for the ordinary M36 subset. The [comparison record](docs/compatibility.md#engineering2-offline-deployment-comparison)
covers engineering.2 bundle and image plus the local service, configuration and pre-signing
operator-JWT mode at R1/R3. No hosted results or upgrade claims. Continue M36 before onboarding work.
The next gaps are signed operator-JWT operation, status and online report
references, signed record and application compatibility, and the reviewed
upgrade matrix. The freeze still depends on M35 and final hosted acceptance.

## 2026-12-15 — minimal install and capacity compatibility

The [stock Ubuntu check](docs/operator/installation-rehearsal.md#repeat-the-minimal-ubuntu-install)
passed with the published bundle. The ordinary gate now includes the
[historical capacity rehearsal](docs/compatibility.md#historical-capacity-rehearsal).
Next exercise live roles with separate accounts and an operator-managed
broker. The minimal image check covers CLI startup only.

## 2026-12-15 — ordinary recovery and installation

The [installation record](docs/operator/installation-rehearsal.md) separates
published engineering.2 checks from development builds. The ordinary gate
now exercises a fresh-keyring administrative restore and parses 19 CLI
examples. Next repeat the [walkthrough](docs/operator/first-run.md) with
an independent operator on clean hosts. Keep the M35 hold in place.

## Local delivery and onboarding checks

Use `./scripts/dev/verify.sh ordinary` for the focused development checks.
It builds the local binaries, checks the documented commands with both
CLI parsers, tests staged acknowledgement completion and runs an offline
delivery exercise through a client and broker restart. It uses disposable
state, the development profile and NATS 2.14.5. It downloads the pinned
broker if missing. Keep the full qualification gate separate.

The [first-run sequence](docs/operator/first-run.md) now checks offline
state before startup and online state after both roles are running.
The [restart procedure](docs/operator/routine-restart.md) needs a live
two-role rehearsal and independent review. Parser success does not prove
the operational sequence. When resuming M35, use a new candidate SHA.
The added integration case changes the discovered NATS partitions.

## 2026-12-15 — M35 partial hold

The maintainer deferred adversarial work. No new sample or alpha signoff
during the pause. PR #41 merged at `468b4ce`. The first sample had two
short-lease failures. Keep the [run records](docs/adversarial-qualification.md#retained-v1-sample-failure).
The second manifest is prepared only. No v2 attempts have been dispatched.

Continue with [ordinary reliability and operator work](docs/milestones.md#remaining-delivery-plan).
Keep the immutable engineering.2 release under its original MIT terms.
The prospective MPL change applies to new revisions.

## Earlier checkpoint — M35 qualification

M34 signed [engineering.2](https://github.com/epochgrid/epochgrid/releases/tag/v0.1.0-engineering.2)
at `5215927`. The [workflow](https://github.com/epochgrid/epochgrid/actions/runs/49672204618)
and independent local consumer verification passed. Engineering.1 remains
a draft. Preserve its tags. PR #38 fixed an audit writer race and PR #39
separated protected draft access from read-only execution.

Follow the [M35 register](docs/adversarial-qualification.md) for AQ-AUDIT-03
and AQ-RUNTIME-01. Next review remaining disclosure and worker coverage,
freeze the candidate manifest and agree the cold sample before dispatch.
No alpha scope signoff or new release is implied.

## Earlier checkpoint — public candidate verified

[PR #36](https://github.com/epochgrid/epochgrid/pull/36) merged as `47f3f60`
after all 26 checks passed. The Linux operator fixture now waits for local
IPC readiness before online validation. Three local operator runs passed.
The CI environment is built once and checked before each import.

Two independent first attempts on that revision passed.

- [Rehearsal](https://github.com/epochgrid/epochgrid/actions/runs/49616315845)
  produced a [proposal and scan record](docs/archive/m34-rehearsal-47f3f60.json).
  Local verification checked all 22 assets, suite identities, checksums and
  review binding. Four distinct SQLite matches appeared in both scans
  (two High and two Medium). Automated review classified each as unaffected.
  No risk exception was granted.
- [GHCR](https://github.com/epochgrid/epochgrid/actions/runs/49616319345)
  pushed and verified a [public candidate](docs/archive/m34-public-ghcr-47f3f60.json).
  Anonymous tag and digest retrieval, config and all layer hashes passed.
  The two workflows built separate images with different configuration IDs.
  Do not attach rehearsal evidence to the public candidate.

No signed release exists. Requalify the selected release revision. Follow
[release operations](docs/operator/releases.md) for the short-lived settings
credential, protected promotion, attestations and independent consumer proof.
Keep M35 cold sampling and scope review open. The [compatibility inventory](docs/compatibility.md)
and [first run](docs/operator/first-run.md) need freeze and operator acceptance.
GitHub also warned about Node 20 artifact actions running under Node 24.
Review upstream pins before future runner changes.

## Earlier checkpoint — alpha remediation

[PR #34](https://github.com/epochgrid/epochgrid/pull/34) passed CI and
[rehearsal](https://github.com/epochgrid/epochgrid/actions/runs/49454532957).
[PR #35](https://github.com/epochgrid/epochgrid/pull/35) delivered the scratch
runtime on `0855106`. Its [rehearsal](https://github.com/epochgrid/epochgrid/actions/runs/49459621244)
failed at the native dynamic invitation. Independent comparison of its hosted
artifacts with Grype 0.121.3 reduced 34 distinct findings to 17 SQLite matches.
No proposal was produced for that revision.

The remediation branch upgrades SQLCipher to 4.20.0 and SQLite to 3.54.1.
A development scan using the same database found four matches. See the
[automated applicability review](docs/release-review.json). Recheck against
the exact hosted build. An encrypted fixture opened and updated across
4.10.0 and 4.20.0 with all OpenMLS migrations. The wrong key failed.
The Rust minimum is now 1.92. The compiler pin is unchanged.

The Ubuntu 24.04 fixed local series after reconnect handling and separate
core keyrings passed units, secrets, two disconnected joins, three interactive
messaging workflows and two short-lease Auth Callout runs. This precedes
the explicit attachment exclusion and cannot substitute for cold hosted evidence.
Review [TD-002 and TD-003](docs/technical-debt.md) before closing either.
Anonymous GHCR access was verified by digest and tag on 2026-12-15.
The public manifest and config match the historical private candidate. Two
tags were visible. Immutable releases and the release environment restriction
were verified. RELEASE_SETTINGS_TOKEN was absent. A new public Actions
round trip and signed distribution are pending. Track dynamic attachment support in the [post-alpha backlog](docs/milestones.md#post-alpha-feature-backlog).

## Previous checkpoint — milestone 35 TLS trust checks

[PR #33](https://github.com/epochgrid/epochgrid/pull/33) merged as `a2da30d`
after all 25 [PR checks](https://github.com/epochgrid/epochgrid/actions/runs/49448672420)
passed on the prospective merge. The private GHCR and rehearsal evidence below
belongs to the earlier `8fa046d` revision.

On `feature/m35-tls-trust-qualification`, AQ-TLS-02 adds explicit expired-leaf
and untrusted discovered-peer rejection to the existing live TLS workflow.
Both use the production connector and test-only loopback peers. Required NATS
discovery checks that the named case exists. Production TLS policy is unchanged.
The Ubuntu 24.04 isolated run passed in 26.349 s using the cached toolchain,
disposable keyrings, separate worker UID and verified NATS binary. Formatting,
warnings-denied Clippy, build and 83 harness tests passed. This is local
evidence, pending hosted qualification. See the [register](docs/adversarial-qualification.md)
for the remaining M35 gates.

The [post-merge rehearsal](https://github.com/epochgrid/epochgrid/actions/runs/49450466695/job/152224102243) on `a2da30d` failed in the core unit
suite. Qualification blocked rehearsal and no release was created. Keep M34
publication on hold. See [TD-003](docs/technical-debt.md) for the keyring evidence.

The follow-up branch now checks the disposable Secret Service owner's PID.
All 84 harness tests, Ubuntu 24.04 unit and live credential checks, and
AQ-TLS-02 (26.094 s) passed locally with supervision enabled. Next, exercise
this branch in hosted CI and investigate any daemon loss before repeating
qualification on merged main. The vulnerability review and signed consumer
verification remain outstanding.

## Previous checkpoint — main at `8fa046d`

[PR #30](https://github.com/epochgrid/epochgrid/pull/30) merged release tooling.
[PR #31](https://github.com/epochgrid/epochgrid/pull/31) merged the milestone 35
checkpoint including the lock guard and cluster recovery probe. The separate
PR #32 closed without merging. [PR CI](https://github.com/epochgrid/epochgrid/actions/runs/43498734074)
passed with TD-002 quarantined. No release acceptance follows from that result.

## GHCR and signing follow-up

[Run 49444383354](https://github.com/epochgrid/epochgrid/actions/runs/49444383354) completed milestone 33 on `8fa046d`.
All 28 jobs passed. The [private push and fresh pull receipts](docs/archive/milestone-33-ghcr.json)
agree on the source, candidate tag, image configuration and registry digest.
The verified private reference is
`ghcr.io/epochgrid/epochgrid@sha256:e659a1ed571a6ffb74ebf8a5d2588ea94ae2084ada39eb66ae8e8798eec983a6`.
This candidate has no signed release or distribution claim.

[Candidate run 49442566426](https://github.com/epochgrid/epochgrid/actions/runs/49442566426)
qualified the image on protected main. The first push failed with a suppressed
Docker error. Attempt 2 pushed a private candidate and checked its registry
manifest. The pull job selected the failed first receipt (artifact 16835012735)
instead of the second (16834903373). Do not treat that push as a verified pull.

The local workflows distinguish attempts and carry the successful push attempt
into verification. The signing job selects the exact archive and checks the source,
lockfile, suite results, public pull receipt, scan bindings and source review.
Recipients verify those evidence bindings and reconstruct review decisions.
Read-only verification jobs run smoke checks on downloaded payloads. The local
changes passed Actionlint 1.7.12 and 83 harness tests. They still need hosted
validation. Neither candidate dispatch includes the local changes.

Protected main is enabled. The new `release` environment restricts deployments to
protected branches and immutable releases are enabled. The required short-lived
settings token was absent at preflight. The local CLI lacks package
read scope. The Actions token verified private visibility and package ownership.
Public distribution requires a separate owner decision.
The [engineering rehearsal](https://github.com/epochgrid/epochgrid/actions/runs/49439657296)
passed for `8fa046d`. All 22 asset sizes and hashes, the archive checksum and
both SPDX scan bindings verified locally. The [archived proposal and scans](docs/archive/milestone-34-hosted-rehearsal.json)
record 22 Rust/native and 34 image matches (34 distinct ID/package/version
tuples). Both include the same critical SQLite match, `BIT-sqlite-2025-3277`.
Applicability and native source review remain open. The rehearsal did not publish a release. Follow [release operations](docs/operator/releases.md)
before publication. M34 acceptance and M35 scope
review remain open. See the [roadmap](docs/milestones.md) for subsequent gates.

On Ubuntu 26.04 the baseline build, unit gate and harness passed. Both explicit
TD-002 checks failed on their first attempts. The three-second lease integration
case returned a request timeout at 29.942 s. The six-second lease TUI case failed
at Bob to Alice after 50.866 s with a retained draft and a pre-send sync timeout.
Keep both failures distinct until operation-level evidence connects them.

## Local changes under test

The unchanged integration rerun passed in 48.08 s. After diagnostic changes,
four TUI checks passed. The integration check passed once and then failed at
34.60 s waiting for a JetStream publish ACK in Alice's outbox after member
removal. The backtrace identifies the operation, not the cause. A separate
Ubuntu 26.04 unit run lost Secret Service access (control socket refused,
39 core failures). Preserve both failures. No quarantine has been removed.

Pre-send timeouts now include a fixed operation label. The integration test
adds context to invitation, join, policy and revocation failures. The local
recovery change permits one additional outbox pass only for dynamic devices
after a publish ACK timeout across a reconnect. It repeats the transparency
and revocation checks before reading pending ciphertext. Confirm the actual
reconnect path with a controlled lost response before closing TD-002.

The edited Ubuntu 26.04 build, formatting, warnings-denied Clippy, unit gate,
AQ-DELIVERY-01/02, dynamic integration (73.68 s) and dynamic TUI (38.732 s)
passed. These local checks do not count toward the cold hosted sample. The
hosted rehearsal predates all these edits.

The offline Ubuntu 24.04 builder compiled the edited sources. The first execution
log ended during the core suite when temporary storage was constrained. After
moving the build directory to workspace storage and setting an 8 MiB memlock
limit, the same binaries passed the unit gate, dynamic integration (69.537 s)
and dynamic TUI (25.775 s). SQLCipher reported memory-lock failures on both
hosts even in passing runs. No memory-lock guarantee is inferred.

The [first-run](docs/milestone-37-plan.md) and [operator documentation](docs/milestone-38-plan.md)
acceptance proposals await review. No compatibility freeze is claimed.

## Historical implementation notes

PR #31 local follow-up (2026-11-13): its hosted Linux bundle configuration-cluster
failure is a post-quorum-loss registration rejection, separate from the lock
repair below. The local candidate checks all enrolled consumers and a live R3
majority during fixture recovery, and adds sanitized rejection stage/category
logs. See the [investigation and validation](docs/archive/pr-31-cluster-validation.md).
The unchanged local baseline passed; the hosted root cause remains unproven.

The credential-lock branch started from milestone 35 checkpoint `274005e`. The credential-lock failure now has a deterministic
fork/exec reproducer and an explicit owner-process unlock guard across all eight
production lock sites. AQ-LOCK-01/02 are required in the ordinary unit gate,
bringing its named inventory to 28. See the [repair evidence](docs/archive/td-003-lock-validation.md)
for validation and limits: five ordinary Ubuntu 24.04 unit gates (155 tests each),
live keyring checks, all 16 retained NATS cases and all four BYO modes passed.
TD-003 remains open: the first local sample exposed a
separate GNOME Keyring 50 daemon crash on Ubuntu 26.04, and cold hosted evidence
and the older failover investigation remain outstanding. No retries, concurrency
reduction, quarantine changes or plaintext credential fallback were added.

Milestone 35 implementation has started after reviewing its plan against the
milestone 34 tooling below. See the [qualification register](docs/adversarial-qualification.md)
and [local evidence](docs/archive/milestone-35-local-validation.md). The unit gate
initially required 26 named security cases, including new concurrent-redemption, hostile IPC
and seeded wire regressions. Broader fault/parser work, TD-002 reproduction,
hosted sampling, final artifact qualification and reviewed scope remain pending.
The [bounded follow-up](docs/archive/milestone-35-bounded-validation.md) adds IPC
mutations, mandatory 512 MiB parser limits, both R3 quorum-loss schedules and mapped
delivery recovery cases. Both R3 modes and delivery cases passed. An ordinary unit
run failed on credential lock contention; a traced diagnostic gate subsequently
passed without reproducing it. The separate AQ-F04 repair is recorded above;
broader TD-003 remains open. No quarantines were
removed and no runtime or distribution contract changed.

Branch `feature/milestone-34` implements the engineering release pipeline on top
of milestone 33. Main advanced to `5060a35` (documentation cleanup, PR #29) during
implementation and has been merged into this branch before review.

Use [the roadmap](docs/milestones.md) for delivery status, the
[acceptance plan](docs/milestone-34-plan.md) for gates, and
[release operations](docs/operator/releases.md) for setup, consumer verification
and recovery. The implementation includes read-only rehearsal, qualification
receipts, compiled/native SPDX inventories, pinned scanning, signed consumer
policy, protected publication, collision/resume handling and durable distribution
attestations. Workspace version is `0.1.0-engineering.1`; nothing was published.

[Local validation](docs/archive/milestone-34-local-validation.md) records 74 passing
harness tests, Actionlint, native phase results, all five bundle suites, all five
image suites and the role-boundary proof. It also preserves the first core-unit
keyring failure and subsequent unchanged isolated pass. TD-001/002/003 remain open.
The real [local scan](docs/archive/milestone-34-local-scan.json) is unreviewed.

Milestone 34 is not marked complete. Hosted acceptance needs reviewed code on
protected main, release-environment/immutability setup, a short-lived settings-read
credential, milestone 33 candidate transport, reviewed vulnerability/native
coverage, and an explicitly authorized engineering prerelease with real signatures
and durable consumer proof. PR CI and hosted release evidence cannot be inferred
from local tests. No repository settings, public tags, releases or package
visibility were changed.
