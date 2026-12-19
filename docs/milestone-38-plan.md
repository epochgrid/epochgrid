# Milestone 38 — operator documentation acceptance

[Engineering.3 installation and restart](archive/m38-engineering-3.md)
passed automated checks on both formats for configuration/R1. Independent
M37 review continues separately. Keep OP-01 open for those results.
[Automated OP-02 through OP-06 exercises](archive/m38-operator-exercises.md)
passed on both configuration/R1 formats after corrections. The [broker handoff and retirement](archive/m38-broker-handoff.md)
passed engineering checks for both formats, both authorization modes and
R1/R3. Second-operator review and disposition of findings remain open.

Validate the shipped instructions against the
frozen [compatibility matrix](milestone-36-plan.md) and the
[first-run walkthrough](milestone-37-plan.md). A successful rehearsal alone
does not establish support for a version, platform or recovery path.

Start with the [same-version restart rehearsal](operator/routine-restart.md)
to establish a baseline before changing binaries, configuration or storage.

## Operator exercises

Use a disposable deployment with synthetic identities, separate Linux accounts
and a broker controlled by the operator. Have a second operator follow only the
published instructions. Record every undocumented dependency or manual repair.

| ID | Procedure | Evidence required |
| --- | --- | --- |
| OP-01 | Verify and install the [bundle](operator/linux-artifacts.md) and [digest-pinned image](operator/containers.md) | Consumer verification succeeds on clean hosts and rejects a mismatched artifact before execution. Reproduce FR-01 through FR-06 |
| OP-02 | Provision [NATS](operator/byo-nats.md), rotate [TLS trust](operator/tls.md) and restart roles | Record the operator handoff for both authorization modes and R1/R3. Wrong trust fails closed. Correct trust restores authenticated readiness and preserves accepted work |
| OP-03 | Investigate a capacity limit and a broker outage with [diagnostics](operator/diagnostics.md) | Identify the failing dependency, apply the documented remedy and demonstrate recovery without losing acknowledged history or exposing credentials |
| OP-04 | Exercise each supported upgrade edge and an unsupported input | Preserve the original fixture. Verify identity, history, grants and [audit continuity](operator/audit.md) after upgrade. Unsupported transitions must refuse safely. Demonstrate only documented rollback paths |
| OP-05 | Export audit evidence, exercise retention and restore [administration recovery](encrypted-recovery.md) into a fresh home | Verify export integrity, wrong-key rejection and restored administrative identity. Document separate broker backup ownership. Never promise transcript or MLS ratchet restoration |
| OP-06 | [Revoke and remove](operator/retirement.md) a disposable installation | Distinguish reversible shutdown from deletion. Verify denied access after revocation and account for keyring entries, homes, exports and broker resources. Preserve unrelated tenants and retained evidence |

## Sign-off

For every row record the document revision, exact release digests, tested matrix
cells, observed result, sanitized evidence and reviewer. Review any exclusions
against the supported scope. Rerun failed procedures after edits. Block sign-off
on contradictory instructions, accidental data loss, undocumented trust changes,
secret disclosure or missing recovery evidence. The release decision separately
requires the [roadmap](milestones.md) gates and explicit publication approval.
