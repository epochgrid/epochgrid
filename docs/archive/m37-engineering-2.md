# M37 automated engineering.2 rehearsal

On 2026-12-17 UTC the verifier used the [walkthrough at 2663c75](https://github.com/epochgrid/epochgrid/blob/2663c75186c54a46d6e0684927a3ffe5827c22e7/docs/operator/first-run.md)
and exported [engineering.2](https://github.com/epochgrid/epochgrid/releases/tag/v0.1.0-engineering.2)
at `5215927a849a2ccc1f0ee91a829a1e2605bda710`. The signed binaries
predate the PR's new error guidance. These observations are from disposable
local fixtures. The [independent worksheet](../milestone-37-plan.md#review-worksheet)
remains empty.

## Artifact and platform checks

The [consumer verifier](../operator/releases.md#verify-as-a-consumer) with
GitHub CLI 2.100.0 verified signatures, distribution, provenance, policy
and bundle integrity against the cached assets of run 49672204618.
The [minimal install](../operator/installation-rehearsal.md) passed on
Ubuntu 24.04.5 x86-64. Both executables in each format reported
`0.1.0-engineering.2`.

| Object | SHA-256 |
| --- | --- |
| Linux archive | `ff8de40795e945de815f2132b639dcea4dcbb2850213c04c040f7812425b6210` |
| GHCR manifest | `2a8f87c8f164f559dce80582be97ab2d2a558bc341523c4079d9ca7040114bb1` |
| Image configuration | `d903c8c96e523aa1f675508ce83e38b46ea396c16c1f06fd1b5d323e3267aac5` |

A preliminary check stopped because Docker returned the manifest digest
as the image ID. Hashing the configuration blob in the saved image matched
the signed configuration digest. Always select the registry manifest for
[deployment preflight](../compatibility.md#deployment-preflight).

## FR-01 through FR-03

Local extensions of the [offline comparison](../../scripts/dev/check-compatibility.py)
ran on the extracted bundle and digest-pinned image with networking disabled.
For both R1 and R3, in both modes, the exported public files and offline reports
matched the reference fixtures. A second initialization refused to overwrite
state. Hashes of auth.json, credentials.json and auth.sqlite were unchanged.
Binding to the authority's own UID failed in all eight cases.

- Configuration mode passed offline. Removing access to trust roots or the
  session bus separately produced the expected failed check and remediation.
  Restoring the inputs returned validation to success.
- Operator-JWT stopped before service startup. Missing external signing
  blocked role binding and failed offline validation as expected. No live
  operator-JWT broker was exercised in this local rehearsal.

## FR-03 through FR-06

A temporary driver adapted the [role fixture](../../scripts/release/prove-image-boundary.py)
for each distribution. The bundle ran on Ubuntu 24.04.5 and the image ran
directly. An internal Docker network connected a disposable NATS 2.14.5 TLS
broker in configuration mode at R1. Authority, control, Alice and Bob each
used their own UID, home and Secret Service. No source checkout was mounted
in application containers.

Both backend roles passed offline validation, ordered startup, authenticated
readiness and online validation. Bob's first invitation expired unused. The
replacement retained the canonical ID. The clients enrolled separately,
verified each other's full fingerprints, created and joined a channel,
exchanged messages and recovered one sent while Bob was offline.
The final interactive runs checked one copy of every test message on Bob's
screen and in both clients' CLI histories. After an unrelated trust store
prevented verification, restoring the original CA preserved both fingerprints
and histories. Locking Bob's collection blocked fingerprint access with an
unlock hint. Restarting the provider with the original collection and checking
its unlocked state restored access. No identity was reinitialized.

| Attempt in execution order | Seconds including setup and cleanup | Observation |
| --- | ---: | --- |
| Bundle CLI | 17.685 | Passed through trust recovery |
| Image CLI | 17.672 | Passed through trust recovery |
| Bundle TUI 1 | 40.673 | Timed out waiting for history. The driver could close Alice on a draft match. Removed the leftover test container and network. |
| Bundle TUI 2 | 20.216 | Transcript and trust checks passed. The first unlock procedure did not restore fingerprint access. |
| Bundle TUI 3 | 20.703 | Passed after waiting for the transcript, keeping Alice connected and confirming the original collection was unlocked |
| Image TUI 1 | 20.664 | Passed with the corrected procedure |

These times describe whole runs. The temporary driver was separate from
hosted CI. No per-step reviewer durations were inferred. The independent
walkthrough must still cover both formats and all broker combinations,
including consumed-token refusal, visible failed-send draft retention and
recovery with the operator's own keyring manager. Do not infer those results
from unattended tests or reuse this record as a release approval.
