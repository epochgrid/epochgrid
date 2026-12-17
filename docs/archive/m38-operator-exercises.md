# Engineering.3 operator exercises, 2026-12-17 UTC

Automated rehearsal by Codex against guide baseline
`1409882c145dc401abeae9f4aa494754b4ec3ab0` with the corrections accompanying
this record. See [exact artifact hashes and provenance](m38-engineering-3.md)
and [chronological receipts](m38-operator-evidence.json). The release commit
is recorded in each receipt. Independent reviewer pending.

Both the bundle binaries and pinned image ran with disposable Ubuntu 24.04.5
fixtures, separate authority, control, two client and fresh restore UIDs,
isolated Secret Service sessions and TLS NATS 2.14.5 configuration/R1.
Each run began with new synthetic identities and channel membership.
Only check outcomes and timings were retained here.

| Exercise | Observed on both formats |
| --- | --- |
| OP-02 | Staged both roots with the original leaf, reloaded NATS with the replacement leaf for the original key, checked new trust and observed old-only online refusal. Restarted with overlap then new-only trust. Original acknowledged history survived. |
| OP-03 outage | Local status returned zero during failed online auth and control checks. Restored the same broker and stores, required both connection observations connected and online validation, then restarted control and authority in documented order. Checked fingerprints, original history, ordered offline pair on two reads and reply. |
| OP-03 capacity | With two retained users and limit two, a third invitation exited 1 with capacity exhaustion and empty stdout. Replaced the stopped policy with limit 32, restarted and successfully issued for the same handle. |
| OP-04 | Mixed engineering.2 client and engineering.3 inventory failed preflight before opening homes. Same-version restart retained access, identity and history with stable audit store and advancing upper bound. The frozen matrix declares no supported in-place upgrade. Inventory refusal alone gives no runtime mixed-version guarantee. |
| OP-05 | Verified 113 records in two pages at limit 100. Authorized through sequence one, dry run deleted zero, applied once on disposable data and verified the new range from two. Cursor zero was refused. A second export's recovery secret failed against the first package without creating a home. Correct restore matched identity with messaging disabled. |
| OP-06 | Revoked the disposable laptop. Fresh registration exited 1 while the other identity registered successfully. Preserved audit state through shutdown and disposed of isolated fixture resources. Shared-tenant isolation and physical erasure were outside this exercise. |

## Failed attempts and corrections

The first bundle outage run failed a clean-stop assertion while NATS was
down. The receipt cannot attribute the exit to a particular role. In the
second run online checks recovered but a fresh client history request failed
before restart. The passing runs followed the [revised recovery order](../operator/diagnostics.md#broker-outage-while-roles-still-answer).
Uninterrupted automatic client recovery remains unproven.

The first bundle lifecycle run rejected the expected v1 coverage warning.
The corrected [checker](../../scripts/operator/verify_audit.py) requires the
warning and checks only the frozen retained range. Both formats passed on
fresh fixtures after the correction.

## Open acceptance work

Repeat the handoff with JWT/R1 and configuration and JWT/R3. Record broker
evidence of denial, retained tenant checks and resource disposition. A second
operator must follow the revised guides, review exclusions and record results
against the [acceptance table](../milestone-38-plan.md). Independent M37
first-run review remains separate.
