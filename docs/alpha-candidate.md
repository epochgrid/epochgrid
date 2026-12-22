# EpochGrid 0.1.0-alpha.1 preparation

The workspace version selects the evaluation channel. Publication remains
pending. The signed [engineering.3 release](operator/releases.md#expected-engineering3-identifiers)
is the independent review target. Never substitute a rehearsal download.

## Scope and release notes

Ubuntu 24.04 x86-64, separate authority and control UIDs and unlocked Secret
Service sessions, encrypted local state, operator-managed TLS NATS in
configuration or operator-JWT mode with R1 or R3. Use fresh homes and one
verified release across all roles. Restart only with unchanged artifacts.
Keep earlier deployments separate. No in-place upgrade or rollback is qualified.

Changes since engineering.3 cover consumer verification, operator instructions,
candidate versioning, release policy and security regression tests. No protocol
or storage format change is intended. The software remains unaudited.
Use disposable test data. See [trust boundaries](threat-model.md),
[compatibility](compatibility.md) and [technical debt](technical-debt.md).
Dynamic attachments and live typing are excluded. Prefer default leases.
Shared-keyring test reliability remains open.

## Evidence and decision

| Gate | Required record |
| --- | --- |
| Security and compatibility | [Frozen sample and expanded inventory](adversarial-qualification.md) and [M36 contract](compatibility.md#m36-freeze-record). Require the candidate CI results, including short leases. |
| Independent first run | Pending [M37 worksheet](milestone-37-plan.md#review-worksheet) and affected IR-01 through IR-05 retests. Preserve original attempts. |
| Operator acceptance | [Installation](archive/m38-engineering-3.md), [lifecycle](archive/m38-operator-exercises.md) and [broker matrix](archive/m38-broker-handoff.md) cover engineering exercises. Pending independent [OP-01 through OP-06](milestone-38-plan.md#sign-off) evidence and exclusions review. |
| Release rehearsal | Record protected main SHA, workflow run and attempt. Check proposal asset hashes, native gate, five bundle suites, five image suites, role boundary, both SPDX inventories and reviewed scans. |
| Publication | Pending independent decisions and explicit owner approval. Refresh the short-lived settings credential immediately before dispatch. |

Use [release operations](operator/releases.md) for dispatch and verification.
Freeze the rehearsed main SHA. Record independent decisions against the exact
reviewed bytes and guide revision. Explain any differences from the candidate.
If main changes, repeat affected acceptance checks and rehearse the new SHA.
Refresh the source review if the seven-day window expires or findings change.

Publication rebuilds and qualifies its own bytes. Require the public GHCR
readback, signed provenance, immutable release, distribution attestation
and fresh consumer verification from that run before announcing availability.
