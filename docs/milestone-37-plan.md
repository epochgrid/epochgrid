# Milestone 37 — first-run acceptance

Use the [walkthrough](operator/first-run.md), the supported scope from
[milestone 35](milestone-35-plan.md), the [compatibility matrix](milestone-36-plan.md)
and the verified artifacts from [release operations](operator/releases.md).
The [automated engineering.2 rehearsal](archive/m37-engineering-2.md)
covers offline checks and a live configuration/R1 subset. Independent
first-run acceptance remains open.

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

## Review worksheet

Run the [worksheet helper](../scripts/release/first_run.py) on the verifier
with the trusted release tools and Python 3.11 or newer. Keep the checkout
off the application hosts. Set `RELEASE` to the independently verified
RELEASE.json and `DOCS_COMMIT` to the full Git commit of the exported guide.
Choose a new private `WORKSHEET` file for each release and documentation pair.

```sh
(umask 077; set -C; python3 scripts/release/first_run.py --release "$RELEASE" --docs "$DOCS_COMMIT" > "$WORKSHEET")
```

Rehearse each format independently with both authorization modes at R1 and
R3. Use the bundle on all roles for the bundle rows and the registry digest
on all roles for the image rows. Confirm platform, tag, revision and observed
digests before filling any row. The worksheet names the responsible session
for each observation. Require both clients for a shared client result.
Include the replacement and binding trials in FR-04 and each recovery and
identity comparison in FR-06. Expected refusals count as a pass only when
the documented preservation and recovery checks also succeed.

Append one object to the relevant `attempts` list per observation, for example
`{"seconds": 12, "result": "blocked"}`. Measure each step separately and round up to whole seconds. If a timer
was missed, preserve the untimed observation privately and repeat the step
with a timer. Do not estimate timings from a group of commands.
Use only `pass`, `fail` or `blocked`. Append retests after failures. Preserve
prior worksheets when the revision changes. Keep a separately reviewed
sanitized issue reference for each failure, keyed by deployment, step and
attempt number. Never paste raw diagnostics into the worksheet.

```sh
python3 scripts/release/first_run.py --release "$RELEASE" --docs "$DOCS_COMMIT" --check "$WORKSHEET"
```

A zero exit indicates complete entries with passing latest observations.
The helper cannot authenticate artifacts, detect deleted observations or
establish independent review. Preserve the original evidence and reviewer
decision. The development TUI fixture uses isolated keyrings and a local
plaintext broker. Its mutual fingerprint, restart and history checks complement
the production TLS tests. Neither substitutes for this walkthrough.

## Exit criteria

A reviewer unfamiliar with the setup must complete the documented path without
undocumented commands, privilege sharing or manual edits to stored state. Record
revision, artifact digests, platform, mode, durations, sanitized check IDs, failures
and recovery results. Recheck affected steps after corrections. Carry the verified
sequence into [milestone 38](milestone-38-plan.md).
