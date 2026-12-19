# EpochGrid independent first-run review

## 1. Clone the repository on the verifier

```sh
git clone https://github.com/epochgrid/epochgrid.git
cd epochgrid
git switch main
git pull --ff-only origin main
git status --short --branch
export DOCS_COMMIT="$(git rev-parse HEAD)"
printf '%s\n' "$DOCS_COMMIT"
```

Record this full documentation revision and confirm a clean checkout. Keep it
fixed for the review. If you already started an earlier review, preserve your
original account of the experience and worksheets. Use a separate checkout,
new worksheet and fresh deployments for the revised guide. Identify yourself
as a returning tester for any retest.

Your assignment is to evaluate **v0.1.0-engineering.3** as an unfamiliar
operator. The primary objective is M37 first-run acceptance. The secondary
objective is M38 operator acceptance. Work only on disposable deployments.
Report whether you are a human reviewer or an AI agent, prior familiarity,
who performed each role and any outside assistance.

## 2. Keep the first experience independent

Begin with `README.md`, `docs/README.md`, `docs/operator/first-run.md`,
`docs/milestone-37-plan.md`, `docs/operator/releases.md` and
`docs/compatibility.md`. Follow their operator-facing references. Read
the trusted verification and worksheet tools as needed.

Until you have saved your independent results, avoid earlier reports,
`HANDOFF.md`, `docs/archive/`, PR discussions, development fixtures,
implementation code and other reviewers' notes. If blocked, record what you
tried, what you expected and the wording you saw. Continue unrelated checks.
If help becomes necessary, mark where unaided testing ended. Record assisted
retests separately. Do not edit software, instructions or stored state to
turn an observation into a pass.

**Human reviewer** — Start with the bundle, configuration authorization
and R1. Record your own experience before asking for hints. A single
deployment is useful evidence. If your assignment ends there, submit your
partial worksheet and mark the other rows untested. Do not sign off the
whole matrix.

**Full acceptance reviewer** — Complete all eight combinations independently
and attempt the M38 procedures. A human usability assessment remains separate
from an automated review. Report missing infrastructure and uncovered cases
explicitly.

## 3. Prepare the environment and evidence directory

On the verifier, run from the checkout root in one persistent shell.

```sh
umask 077
export REVIEW_DIR="$(mktemp -d "$HOME/epochgrid-review.XXXXXXXX")"
export WORKSHEET="$REVIEW_DIR/m37-first-run-worksheet.json"
printf '%s\n' "$REVIEW_DIR"
```

Keep evidence private and outside the checkout. Agree with the owner on
retention, independent receipt verification and disposal before testing.

- Use a trusted verifier with Python 3.11+, the release guide's dependencies
  and public network access. No maintainer credentials are required.
- Use fresh Ubuntu 24.04 x86-64 application environments with sufficient
  memory and disk, separate Linux accounts for authority, control, Alice
  and Bob, and independent Secret Service sessions. Keep authority and
  control on the same host. Verify each owner can unlock the original
  collection later. Keep role sessions alive through retirement.
- Arrange operator-managed NATS 2.14.5 with TLS and JetStream. Coordinate
  account administration, agreed capacities and custody of broker keys.
  Use three actual broker processes with independent stores for R3. Record
  whether they share a host. Do not infer physical host resilience.
- Provide Docker and Compose for image cases and real interactive terminals
  for both clients. Use only verified published application artifacts on
  application hosts. Keep source, compilers and developer fixtures off them.
- Use synthetic messages and disposable identities. Never use production
  resources, personal keyrings or live user credentials. Keep secrets out of
  arguments, logs, reports and screenshots.

## 4. Verify as a public recipient

Follow **Verify as a consumer** in `docs/operator/releases.md` using the
newly cloned verifier. Time this step as it happens. Keep the timing and any
blocked attempts in private notes until the manifest is authenticated.

1. Use a fresh verifier session without GitHub login or registry credentials.
   Follow the documented anonymous path. Record whether the guide alone
   explains where to obtain assets and trusted expected values.
2. Record the release source revision separately from `DOCS_COMMIT`. Compare
   the manifest hash, archive hash, registry digest and image configuration
   against the reviewed guide. Require the full verification policy to succeed.
   Check published provenance, distribution evidence, both SPDX inventories
   and vulnerability dispositions. Record which checks you actually performed.
3. For an independent negative control, use a separate copy of the assets,
   change one byte in the copied archive and rerun verification without
   `--execute`. Require a refusal before execution. Preserve original assets.
   If a negative control succeeds unexpectedly, stop deployment and report it.
4. If you have ordinary read access, separately exercise the documented
   authenticated route. Record it as untested if unavailable. Never request
   release administration credentials or replace verification with a hash.
5. Transfer verified artifacts and matching exported guides to the target
   hosts. Keep `RELEASE` set to the absolute path of the verified original
   `RELEASE.json` on the verifier. If verification is blocked, submit the
   blocker and stop dependent work.

## 5. Create the worksheet and run the walkthrough

```sh
( set -C
  python3 scripts/release/first_run.py \
    --release "$RELEASE" --docs "$DOCS_COMMIT" > "$WORKSHEET"
)
```

Confirm success before continuing. Preserve the blank worksheet separately.
Follow `docs/operator/first-run.md` in order. Apply the criteria in
`docs/milestone-37-plan.md`. Keep a fresh deployment inventory for each
combination with authority, control, Alice and Bob in the documented order.
Compare the original record **before** restarting, including after an
interruption. Preserve homes and stop on any mismatch.

| Order | Format | Broker authorization | Replicas |
| --- | --- | --- | --- |
| 1 | Bundle | Configuration | R1 |
| 2 | Bundle | Configuration | R3 |
| 3 | Bundle | Operator-JWT | R1 |
| 4 | Bundle | Operator-JWT | R3 |
| 5 | Image | Configuration | R1 |
| 6 | Image | Configuration | R3 |
| 7 | Image | Operator-JWT | R1 |
| 8 | Image | Operator-JWT | R3 |

Use the same format on all roles within each row. Use fresh homes, accounts
and stores for each deployment. Pin images by verified registry digest.

| Step | What to observe |
| --- | --- |
| FR-01 | Verify installation, version, trust, role separation and credential availability. Record every prerequisite you had to discover. |
| FR-02 | Initialize, repeat safely and bind the roles. Follow the broker handoff. For JWT use complete public subjects from fresh accounts. Confirm incomplete delegation is refused. Check account and server budgets before provisioning and inspect all five resources afterward. |
| FR-03 | Distinguish offline coverage from online checks. Record authority reconciliation before control starts, then the handshake, both statuses and validation across every advertised endpoint. |
| FR-04 | Exercise independent enrollment, replacement and binding refusal, mutual fingerprint comparison, invitation and join. Check both clients. |
| FR-05 | Use the interactive clients for two-way messaging, offline delivery, restart and history. Observe a failed submission, preserved draft and explicit retry. Distinguish queueing from failure. Confirm one copy per accepted message on both clients. |
| FR-06 | Exercise a locked collection and wrong CA in separate trials. Correct each condition using the original state. Compare identity and history after each recovery. |
| Administration | Complete the separate offline recovery exercise in a fresh collection. Compare user, device and fingerprint even if the restore output is unavailable. Check that messaging is disabled. |

For usability, record where you looked first, which controls you found unaided
and any confusing feedback. Include discovering channels, status, fingerprint
verification, older messages, draft state and the meaning of recovery-only
mode. Record observations before reading implementation details.

### Record attempts as they happen

Use a separate timer for each worksheet step and round up to whole seconds.
Never estimate individual timings from a batch. Preserve untimed notes and
repeat missed measurements if safe. Append to the relevant `attempts` list.
For example, `{"seconds": 12, "result": "blocked"}`. Use only `pass`, `fail`
or `blocked`. Leave unattempted entries empty. Keep prior attempts and
snapshots before retests. A successful assisted retest does not erase a
first-run blocker. Never copy results across deployments.

Run the checker even for a partial review and record its actual exit status.

```sh
python3 scripts/release/first_run.py \
  --release "$RELEASE" --docs "$DOCS_COMMIT" --check "$WORKSHEET"
printf 'Worksheet check exit %s\n' "$?"
```

A partial worksheet is expected to fail completeness. A zero exit alone
does not establish unaided acceptance.

## 6. Review operator procedures before teardown

Preserve the first-run observations. Use `docs/milestone-38-plan.md` and
the referenced operator guides. Record each OP result separately from FR
observations. Identify the operator, deployment, procedure, observed outcome
and evidence or reason for every exclusion.

- **OP-01** — Confirm the artifacts and negative verification control.
- **OP-02** — Record both broker handoffs and replica counts. Validate the
  final CA and leaf before starting the staged trust change. Check new,
  overlapping and obsolete trust on each endpoint. Verify accepted history
  and new delivery. Report failover separately from replica health.
- **OP-03** — Exercise documented capacity and outage recovery. Compare
  local status, online checks and real client delivery.
- **OP-04** — Test an unchanged restart and refusal of a substituted digest.
  Follow the frozen compatibility matrix. Only use approved, separately
  supplied historical fixtures for narrowly supported administrative
  transitions. Identify unavailable inputs or exclusions. Never attempt
  an unsupported in-place upgrade or downgrade.
- **OP-05** — Arrange a separate recipient for export receipt comparison.
  Exercise authorized retention only on disposable records. Verify wrong
  recovery secret refusal and administrative identity continuity. Record
  broker backup ownership separately.
- **OP-06** — Plan an isolated second tenant before retirement. Confirm
  explicit broker denial for a revoked device, retained access and unrelated
  tenant data and service continuity before and after authorized removal.
  Account for keyrings, homes, broker resources, exports and retained evidence.
  Preserve unrelated resources. Record cleanup and outstanding custody decisions.

## 7. Return a sanitized report

Save independent observations before comparing with previous engineering
records. Do not push changes, publish findings or send evidence externally.

| File | Contents |
| --- | --- |
| `independent-review.md` | Reviewer type, environment, revisions, digests, scope, independence limits, usability and decisions |
| `m37-first-run-worksheet.json` | Original worksheet structure with all attempts |
| `worksheet-check.txt` | Checker result and exit status |
| `m37-findings.md` | Findings keyed by deployment, step and attempt with severity, guide section, expected and actual behavior, impact, intervention and retest |
| `m38-operator-review.md` | OP evidence, exclusions, backup and evidence ownership, teardown status |
| `acceptance-matrix.md` | All eight rows against FR and OP steps using PASS, FAIL, BLOCKED or UNTESTED |
| `recommendations.md` | Prioritized fixes and retests |

Rate unsafe operation, data loss, credential exposure or invalid release trust
as critical. Rate blocked essential workflows as high, confusing instructions
or undocumented interventions as medium and minor presentation issues as low.

Give separate **ACCEPT**, **REJECT** or **INCOMPLETE** decisions for M37,
M38 and public alpha readiness. Explain each using observed evidence. Separate
product defects from documentation gaps, reviewer mistakes and environmental
limitations. Withhold acceptance when required evidence is missing.

Review each file for sensitive material. Return only sanitized reports through
the agreed handoff. Do not package the entire working directory, raw audit
exports, application homes, keyrings, recovery packages or operator credentials.
