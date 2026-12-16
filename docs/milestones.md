# Roadmap and deployment status

Status reviewed against `main` at `468b4ce` (PR #41) on 2026-12-15.
This is the single current project-status and delivery-plan index. Merged means
present in main; it does not imply production readiness or a qualified release.
GHCR is public. On 2026-12-15 the anonymous manifest for the original candidate
matched its [archived digest and image ID](archive/milestone-33-ghcr.json).
The signed engineering prerelease is available below. No alpha is published.

## Current delivery

| Work | Status | Scope and next gate |
| --- | --- | --- |
| 24 — protected credentials | Merged, PR #14 | [Linux Secret Service](secret-storage.md); no plaintext fallback |
| 25 — encrypted local state | Merged, PR #15 | SQLCipher databases and independent keyring keys; fresh encrypted homes |
| 26 — operator-owned NATS | Merged, PR #16 | [Configuration/operator-JWT, R1/R3 qualification](operator/byo-nats.md) |
| 27 — initialization and validation | Merged, PR #17 | [Explicit setup/export and offline/online validation](operator/validation.md) |
| 28 — privilege separation | Merged, PR #21 | [Separate authority/control accounts and keyrings](backend-role-contract.md) |
| 29 — capacity | Merged, PR #23 | [Finite application and broker resource bounds](operator/capacity.md) |
| 30 — diagnostics | Merged, PR #24 | [Authenticated runtime status and troubleshooting](operator/diagnostics.md) |
| 31 — audit evidence | Merged, PR #26 | [Encrypted authority audit, export and explicit retention](operator/audit.md) |
| 32 — Linux bundles | Merged, PR #27 | [Verified candidates and extracted-binary qualification](operator/linux-artifacts.md); no release publication |
| 33 — runtime image | Merged, PR #28; hosted PR CI passed | Verified-bundle image, separate-role boundary and full image matrix; [private GHCR round trip passed](archive/milestone-33-ghcr.json) |
| 34 — release publication and supply chain | [Engineering.2 published](https://github.com/epochgrid/epochgrid/releases/tag/v0.1.0-engineering.2) from `5215927` | [Hosted proof](https://github.com/epochgrid/epochgrid/actions/runs/49672204618) covers immutable distribution, provenance, SPDX, scanning and independent download verification. See [release operations](operator/releases.md). |
| 35 — adversarial qualification | Adversarial work paused after PR #41. Reliability work continues | [Plan](milestone-35-plan.md), [qualification register](adversarial-qualification.md): 37 required unit security regressions in the first sample, concurrent redemption/hostile IPC tests and seeded wire campaign; broader fault coverage, TD-002 repeated validation and cold hosted/artifact evidence remain outstanding |
| 36 — protocol/configuration freeze | [Wire and IPC fixtures](compatibility.md) in progress, freeze pending | [Plan](milestone-36-plan.md): independent version contracts, fixed fixtures, explicit compatibility/upgrade matrix and hosted freeze evidence |
| 37 — first-run experience | [Walkthrough](operator/first-run.md) drafted, [acceptance](milestone-37-plan.md) pending | Repeatable setup and actionable recovery without bypassing security prerequisites |
| 38 — operator documentation set | [Plan proposed](milestone-38-plan.md) | Validate the supported install, operate, upgrade, backup/recovery and removal procedures end to end |

Milestone 33 merged in [PR #28](https://github.com/epochgrid/epochgrid/pull/28)
as `57d2739`. [Hosted CI run #90](https://github.com/epochgrid/epochgrid/actions/runs/42326075288)
passed for PR head `1a42ed7`, including image qualification. CI tested the PR
merge candidate; no separate squash-commit build is claimed. The
[archived plan](archive/plans/milestone-33.md) and
[implementation evidence](archive/handoff-m33.md) retain local image results,
the Python 3.12 harness correction and the unexplained native JWT-cluster timeout.
A passing unchanged focused rerun and hosted CI do not establish its root cause.

[Hosted run 49444383354](https://github.com/epochgrid/epochgrid/actions/runs/49444383354) completed milestone 33 on
protected main at `8fa046d`. A fresh runner pulled the private candidate by
digest and verified the image configuration, payload and executables. The
engineering release still requires its own reviewed build and signed evidence.

## Remaining delivery plan

M34 distribution is complete. M35 stays open while adversarial work is
deferred at the maintainer’s request. Three of five cold runs passed. Keep
both failures in the [register](adversarial-qualification.md). The next
candidate needs a new complete sample after the pause ends.

### Work that can proceed during the pause

| Priority | Work | Evidence to retain |
| --- | --- | --- |
| 1 | M35 delivery reliability | Reconnect timing, retained drafts, ordinary message delivery and acknowledgements. Record duplicate counts and observed failures. |
| 2 | M36 compatibility preparation | Inventory file formats, supported versions, matching client and service builds, and upgrade prerequisites. Keep freeze pending. |
| 3 | M37 onboarding | Walk through installation, first conversation and restart on a disposable deployment. Record confusing steps and elapsed time. |
| 4 | M38 operator preparation | Draft routine startup, shutdown, backup, restore and uninstall procedures. Record missing prerequisites and expected results. |

The [M35 acceptance plan](milestone-35-plan.md) still controls signoff.
The [compatibility freeze](milestone-36-plan.md) and alpha qualification
require that evidence. Keep the full CI gate intact. Ordinary PRs run the
combined suite, so stage changes locally during the pause.

### Acceptance sequence

1. Preserve the qualified deployment boundaries during promotion. Keep current
   Secret Service, SQLCipher, peer-UID isolation and operator-owned NATS boundaries.
2. Keep qualification evidence bound to the selected revision. Repeat affected
   checks on the alpha candidate, including any new adversarial assertions.
3. Resolve or explicitly disposition release blockers through adversarial coverage
   and compatibility decisions (35–36). Dynamic Object Store permissions and
   short-lease dynamic messaging remain unqualified; a narrower release must say so.
4. Validate first-run and operator procedures against that supported scope (37–38).
   Existing guides are implementation contracts, not evidence that every release
   installation/upgrade/recovery workflow has been qualified.

Reliability work is tracked once in [technical debt](technical-debt.md): TD-001
live typing, TD-002 short-lease dynamic authorization/messaging, and TD-003 test/CI
reliability. Packaging or one green rerun closes none of them. TD-003 adds no
quarantines. Preserve failing evidence, bounded execution and authorization assertions.

Backend HA, remote authority/control placement, non-Linux credential providers,
ARM64/container-platform expansion and automatic plaintext-state migration are
outside the currently qualified scope; they need explicit future plans.

## What works today

The [README walkthrough](../README.md#local-development) is a static, loopback-only
**development fixture**. Set `EPOCHGRID_PROFILE=development` for its commands.
It is not the operator deployment model.

The production-shaped path uses [operator-owned NATS](operator/byo-nats.md),
[verified TLS](operator/tls.md), [explicit enrollment](operator/auth-callout.md),
[separate backend roles](backend-role-contract.md), and [deployment validation](operator/validation.md).
It supports dynamic admission and normal CLI/TUI messaging, but the short-lease
live workflows require more hosted evidence under TD-002. Dynamic attachments are excluded from alpha. A green default gate does not certify the whole development feature set.

Runtime credentials require [Linux Secret Service](secret-storage.md). MLS private
state, transcripts and registry data use SQLCipher. Offline access also needs the
matching keyring. Existing plaintext homes require fresh enrollment; administration
recovery excludes message history and MLS ratchets. Use [audit upgrade](operator/audit.md)
for established schema-2 encrypted authority homes; never infer downgrade compatibility.

## Post-alpha feature backlog

**Dynamic attachments** are explicitly deferred by the owner on 2026-12-15.
Keep the static development fixture and existing encrypted attachment tests.
Before enabling Object Store transfers for dynamic identities, design per-group
least-privilege upload, download and metadata permissions. Verify isolation from
unrelated groups, expiry, removal, revocation, offline recovery and quotas across
both NATS authorization modes and R1/R3. Exercise CLI and TUI transfers through
the bundle and container, including tamper rejection without plaintext output.
Do not broaden shared bucket grants to enable the feature.

## Earlier delivered scope

| Milestones | Delivered behavior and limits |
| --- | --- |
| 0–10 | Two-device MLS MVP, durable ciphertext, offline catch-up and restart; [acceptance](mvp-acceptance.md) |
| 11–13 | TUI, independent devices, manual verification and bounded authenticated registration history; no global transparency consensus |
| 14 | Static revocation/reload retained for development; production admission/revocation is 21–22 |
| 15 | Encrypted identity-administration recovery; excludes transcripts and MLS ratchets |
| 16 | Encrypted Object Store attachments in the development model |
| 17 | Protected ephemeral transport; live typing UI deferred under TD-001 |
| 18–20 | Device receipts, append-only message relationships and explicit MLS service participants in the development model |
| 21–22 | Canonical enrollment, encrypted Auth Callout, signed policies, exact grants and revocation; live reliability remains TD-002 |
| 23 | Shared production TLS profile, custom/system trust, TLS-first and rotation coverage |

Completed acceptance plans and dated validation results live in the
[archive](archive/README.md). Test totals and local paths there describe old revisions;
use [development](development.md) and [CI](ci-strategy.md) for today's commands.
