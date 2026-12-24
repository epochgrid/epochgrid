# Documentation map

[MLS implementation profile, test evidence and open findings](mls-profile.md)

Use the [roadmap](milestones.md) for milestone status and remaining delivery work.
The [README demo](../README.md#local-development) uses static development fixtures;
operator setup uses dynamic admission and separate backend roles. See the
[compatibility inventory](compatibility.md) for supported combinations and
the [first-run walkthrough](operator/first-run.md) for setup. See
[routine restart](operator/routine-restart.md) for same-version maintenance.
[Engineering.3](https://github.com/epochgrid/epochgrid/releases/tag/v0.1.0-engineering.3)
is published. Independent alpha operator qualification remains outstanding.

## Operator path

Read these in order for a production-shaped deployment. This remains unaudited
pre-release software; see [security](../SECURITY.md).

1. [Linux binary bundles](operator/linux-artifacts.md): candidate identity,
   supported Ubuntu baseline, verification and installation;
   [engineering releases](operator/releases.md) for signed distribution and recovery.
2. [Secret storage](secret-storage.md): host keyring sessions, protected homes,
   missing-key behavior and encrypted-state requirements.
3. [BYO NATS](operator/byo-nats.md) and [TLS](operator/tls.md): broker/account
   ownership, supported configuration/operator-JWT R1/R3 profiles and trust.
4. [Initialization and Auth Callout](operator/auth-callout.md),
   [backend roles](backend-role-contract.md) and [capacity](operator/capacity.md):
   create state explicitly, provision operator resources and bind separate accounts.
5. [Validation](operator/validation.md), [runtime diagnostics](operator/diagnostics.md)
   and [audit](operator/audit.md): inspect, troubleshoot, export and upgrade without
   recreating credentials or silently repairing operator infrastructure.
6. Review [backup ownership](operator/backup.md) and record the
   [installation rehearsal](operator/installation-rehearsal.md). Plan
   [retirement](operator/retirement.md) before removing resources.

The [runtime-container guide](operator/containers.md)
and [Compose example](operator/compose.runtime.yaml)
are present in this checkout. See the
[roadmap](milestones.md#current-delivery) for exact qualification/publication status.

## Client guides

| Topic | Contract |
| --- | --- |
| Terminal operation | [TUI](tui.md), [restart and offline history](recovery.md) |
| Identity | [Independent devices](multi-device.md), [verification](device-verification.md), [revocation](device-revocation.md) |
| Administration recovery | [Encrypted recovery](encrypted-recovery.md); excludes transcript and MLS ratchet backup |
| Messaging features | [Attachments](attachments.md), [receipts](receipts.md), [relationships](message-relations.md), [ephemeral activity](ephemeral-events.md) |
| Service endpoints | [Explicit MLS participants](service-participants.md) |

Each feature guide states its deployment/compatibility limits. Development-fixture
coverage is not proof of dynamic deployment support; typing and short-lease dynamic
messaging retain the limitations in [technical debt](technical-debt.md).

## Design and contribution

- [Architecture](architecture.md), [protocol](protocol.md) and [threat model](threat-model.md).
- [Authentication migration](architecture/auth-migration.md),
  [dynamic authorization](architecture/dynamic-authorization.md) and
  [resource comparison](deployment-resource-contract.md).
- [Contributing](../CONTRIBUTING.md), [development verification](development.md),
  [CI execution](ci-strategy.md) and [optional local hooks](../scripts/hooks/README.md).
- [MVP acceptance mapping](mvp-acceptance.md) for the original two-device baseline.
- [Milestone 34 acceptance plan](milestone-34-plan.md) for release publication,
  signed provenance and consumer verification; release automation is implemented; hosted acceptance remains outstanding.
- [Historical plans and evidence](archive/README.md) for completed acceptance plans,
  earlier local results, CI investigations and old upgrade notes.
- [Adversarial qualification register](adversarial-qualification.md) for required
  security cases, coverage gaps, findings and local implementation evidence.
- [Milestone 35 acceptance plan](milestone-35-plan.md) for adversarial qualification,
  fault recovery and the supported-scope decision; precedes the compatibility freeze.
- [Milestone 36 acceptance plan](milestone-36-plan.md) for protocol/configuration
  versioning, compatibility fixtures and upgrade qualification; not yet frozen.

Keep current project status in `milestones.md`, open debt/restoration criteria in
`technical-debt.md`, behavior in its owning contract, and dated evidence in the
archive. `HANDOFF.md` should be a short work pointer, not a second roadmap.
