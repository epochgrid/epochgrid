# Milestone 37 — first-run acceptance proposal

Review this plan before implementation. Use the supported scope from
[milestone 35](milestone-35-plan.md), the [compatibility matrix](milestone-36-plan.md)
and the verified artifacts from [release operations](operator/releases.md).
No first-run acceptance is claimed.

## Walkthrough

Start with clean Ubuntu 24.04 x86-64 accounts, a provisioned operator-owned
broker and no EpochGrid homes. Use exported release artifacts without a source
checkout. Record which steps require the broker operator, authority, worker
or end user. Keep credentials out of shell arguments, logs and screenshots.

| ID | Action | Required observation |
| --- | --- | --- |
| FR-01 | Verify the bundle or image, inspect prerequisites and select a deployment mode | Version and digest match. Missing TLS roots, unavailable Secret Service or invalid role separation give actionable remediation before serving |
| FR-02 | Initialize once, export broker inputs and complete the operator handoff | Existing homes survive a second initialization attempt. An incomplete operator-JWT setup names the missing external step and cannot start |
| FR-03 | Run [offline validation](operator/validation.md), start authority and control in order, then run online validation | Offline output distinguishes unchecked transport. Authenticated readiness succeeds only after online checks and role handshake |
| FR-04 | Enroll two fresh clients, verify identity, invite and join | Each device has independent credentials. A reused token with a different binding fails. The operator can issue a replacement without resetting existing clients |
| FR-05 | Exchange a message each way, take one client offline, send again and restart | The supported clients recover the channel and display the accepted history exactly once. A failed send visibly preserves unsent text |
| FR-06 | Lock the keyring and supply an incorrect CA in separate trials | Each error identifies a safe recovery step. Unlock or correct trust and restart with the original identity and history intact |

Run the complete path through both supported distribution formats. Cover both
broker authorization modes and R1/R3 wherever provisioning differs. Record the
exact combinations and rationale for shared steps. A development fixture cannot
substitute for the supported deployment. If messaging is excluded by the scope
review, explicitly revise FR-04/05 before acceptance and demonstrate enforcement.

## Exit criteria

A reviewer unfamiliar with the setup must complete the documented path without
undocumented commands, privilege sharing or manual edits to stored state. Record
revision, artifact digests, platform, mode, durations, sanitized check IDs, failures
and recovery results. Recheck affected steps after corrections. Carry the verified
sequence into [milestone 38](milestone-38-plan.md).
