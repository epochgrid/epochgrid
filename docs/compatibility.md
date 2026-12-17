# Alpha compatibility inventory

This is an implementation inventory. The protocol freeze and release baseline
await [M35 qualification](adversarial-qualification.md) and the [M36 acceptance checks](milestone-36-plan.md). No engineering build
is an approved predecessor for a user-data upgrade.

## Operator decisions

Use the same verified release for all clients and both backend roles. Start
with fresh encrypted homes on Ubuntu 24.04 x86-64 and separate Secret Service
sessions. Do not copy encrypted files between accounts. Keep the corresponding
keyring available. Neither downgrade nor mixed-release operation has a support
claim. Stop before an unsupported transition and preserve the original home.
Use [offline validation](operator/validation.md) before startup. A successful
report covers its named checks only.

| Input | Expected behavior | Evidence or remaining gate |
| --- | --- | --- |
| Fresh home on the same release | Explicit setup, no plaintext fallback | Protected-state and BYO suites |
| Same release restart | Reopen with matching credentials, preserve membership and accepted messages | Dynamic TUI restart and offline history |
| Existing encrypted authority schema 2 | Stop roles, take a coordinated backup and use [audit upgrade](operator/audit.md) | `artifact_audit_upgrade` through both distribution formats |
| Manifest v1 with explicit capacity | Read as effective v2 without rewriting the original file | Historical capacity rehearsal below |
| Plaintext, wrong key, wrong role or unsupported state | Refuse. Never delete the original or generate a replacement key to bypass refusal | AQ-STATE-01 and protected-state suite |
| Mixed releases, rollback or other schema changes | No qualified path | Needs historical binaries, interrupted upgrades and tested refusal before any support claim |

### Choosing an installation path

| Starting point | Operator action |
| --- | --- |
| No installed release | Use a single verified distribution and follow [first run](operator/first-run.md). |
| Same release, same artifact digest and intact homes | Use [routine restart](operator/routine-restart.md). |
| Same version but different commit or digest | Treat as a different build. Stop before replacing binaries or opening existing homes. |
| Published engineering.2 to a future alpha | No approved in-place upgrade. Keep existing data intact and use separate disposable homes for evaluation. |

Record the exact source revision, archive SHA-256 or registry digest and
installed roles. See [consumer verification](operator/releases.md#verify-as-a-consumer).
A candidate built after the engineering.2 release can still print the same
version. Compare the selected artifacts before accepting a restart.

## Independent version contracts

Package version changes do not grant protocol or storage compatibility. Each
owner must update the corresponding fixtures, migration policy and operator
guidance together when a contract changes.

| Surface | Contract and owner | Required checks |
| --- | --- | --- |
| Client and backend [wire](protocol.md) | Postcard envelope v1, tags 0–23 in declaration order, 65,536 bytes maximum. Reject unknown version or tag, invalid encoding and trailing bytes. | All 24 reference vectors and AQ-PARSER-01 |
| Registration, transparency, policies and revocation | Core identity and authorization code owns signed field order and separate signing domains. Parsing alone grants no authority. | Registration signing bytes, AQ-DIRECTORY-01 and AQ-GROUP-01. Historical signed vectors still pending |
| Group/application data | MLS state and application encodings have independent lifetimes. Dynamic attachment transfers are disabled. Live typing is outside the support promise. | AQ-MLS-01 and application, receipt and ephemeral tests. Historical interop pending |
| Broker | [Operator contract](deployment-resource-contract.md), configuration and operator-JWT at R1 and R3. Consumer filters and acknowledgement policy must match. | Four BYO suites including quota, authorization and failover assertions |
| [Local IPC](backend-role-contract.md) | Service frame v1, four-byte big-endian length, 1–524288 bytes, strict JSON, five-second frame deadline. Peer UID, sequence and lease checked separately. | Eight IPC operation fixtures, AQ-IPC cases and AQ-PARSER-02 |
| Operator files | Auth v2, role bindings v1, deployment v1/v2, capacity v1. Strict structures reject unknown fields. Only R1/R3. V2 must match the capacity file. | AQ-CONFIG-01 and [validation checks](operator/validation.md) |
| Protected storage | Binding v1, authority schema 3, local schema 8, OpenMLS migration 6. Linux Secret Service and SQLCipher are required. | Live credential suite and read-only schema checks |
| Recovery and audit | [Recovery](encrypted-recovery.md) v2, maximum 1 MiB. Administrative identity only. [Audit](operator/audit.md) has its own retention and export contract. | AQ-IMPORT-01/02 and audit upgrade. Export interoperability pending |
| Machine interfaces | Validation report v1 with offline, online or startup mode. [Status report](operator/diagnostics.md) v1, 16 KiB maximum. [Release evidence](operator/releases.md) is separately versioned. | AQ-REPORT-01, validation, release harness and hosted consumer proof |

## Reference corpus v1

The reference field layouts were transcribed independently from revision
`8e41a291a219f597b26dab096414e6cf5af01253`. Use `./scripts/dev/verify.sh build`
and `./scripts/dev/verify.sh unit`. Tests read checked-in data, never regenerate it.
Synthetic values test representation only. They are deliberately unsuitable
for authenticated admission. The IPC fixture compares JSON semantics while
the wire fixture requires byte equality.

| Input | SHA-256 | Expected result |
| --- | --- | --- |
| [Wire bytes](../crates/epochgrid-core/src/wire/v1-reference.json) | `fc000804e04cc23d60d6479b536a2327aedb7a3876a45e26e7ae00dd1f9f06d0` | Decode all fields and re-encode exactly. Reject every truncated prefix, trailing byte, future version and tag 24 |
| [IPC operations](../crates/epochgrid-service/src/roles/ipc-v1.json) | `dc15fd25659824d6f74b03e5252c204f0b06a91f80052ea8c57b14c2a6e0aa68` | Read and write each operation through a socket pair. Reject duplicate sequence, unexpected fields and unknown operation or version |

## Historical capacity rehearsal

The [capacity snapshot](../crates/epochgrid-core/src/deployment/engineering-2-capacity.json)
is a byte copy of `docs/operator/capacity-default.json` at engineering.2
(`5215927a849a2ccc1f0ee91a829a1e2605bda710`, file SHA-256
`58c09dbed811a755773cea9ff2efd5fc6b6cc60a5daacb39176663018619befb`).
Keep it fixed when current defaults change.

```sh
cargo test --locked -p epochgrid-core --lib \
  deployment::tests::historical_capacity_preserves_v1_files_and_matches_v2_resources -- --exact
```

The test pairs that policy with synthetic R1 and R3 v1 manifests, loads
each twice, checks the original bytes, compares all five stream budgets
and reloads v2 artifacts from a separate directory. It also checks a custom
chat budget. This covers file interpretation only. Broker changes, database
migration and interoperation with engineering binaries remain unqualified.

## Engineering.2 offline deployment comparison

On 2026-12-16 US Eastern, three service builds initialized separate synthetic
homes in both authorization modes using the production profile. Each pass in
the table covers two comparisons per replica count. Configuration mode returned
exit 0. Operator-JWT mode reached the external signing handoff with exit 1 and
`local.auth_config` reporting `operator_setup_incomplete` as the sole failed
check. A match in that mode does not mean that deployment was ready. The R1 and R3 settings describe desired resources. No broker ran during
these comparisons.

| Input | Identity | R1 | R3 |
| --- | --- | --- | --- |
| [Verified bundle](operator/installation-rehearsal.md) | Service SHA-256 `aa736bd0e07be0d865592a1a2c988a536d5fec1ed0719156fd374ac45f600212` | Pass | Pass |
| Published GHCR image | Registry digest `sha256:2a8f87c8f164f559dce80582be97ab2d2a558bc341523c4079d9ca7040114bb1` | Pass | Pass |
| Local debug service | SHA-256 `ab18a2cbbd260b49b5b4837494571a29e97dc1219aa622af615561c7ff479731` from `eb1c02a555697955dae0d03e981346c2ec9ea2b8` | Pass | Pass |

The [fixture inventory](../scripts/ci/compatibility.json) records the source,
format, expected result and checksum of each reference. The new inputs came
from the extracted engineering.2 service in [release run 49672204618](https://github.com/epochgrid/epochgrid/actions/runs/49672204618).
Each deployment fixture groups the seven shared JSON files by filename.
The additional operator delegation fixture uses synthetic public accounts.
The runner substitutes the new home's public issuer, connection and encryption
keys into the fixed delegation template and compares the complete document.
The two connection key references must agree. Reports retain
the original stdout bytes. Private homes, account-specific NATS configuration
and credentials are excluded. Keep references fixed when the implementation
changes. Review changes against the named source before adding new fixtures.

The focused gate verifies inventory hashes, loads the historical data through
the Rust readers and compares fresh CLI output. JSON object order and report
check order are immaterial. All check IDs, outcomes and details must match.
Both coverage checks remain unchecked. Run from the repository root with the
[disposable keyring prerequisites](secret-storage.md).

```sh
./scripts/dev/verify.sh compatibility
```

For an independently [verified release](operator/releases.md#verify-as-a-consumer),
set `BUNDLE` to the extracted directory and `IMAGE` to the cached GHCR digest
reference. Set `FIXTURE` to the trusted local Ubuntu qualification image with
D-Bus and GNOME Keyring. The standalone Docker rehearsal assumes native UID/GID
1000 and uses an offline helper. The helper used here had image ID
`sha256:d8b5847183dd4768c04744abdd51eb13f5b311a11e2a9d88eb4abfbc23156e72`.

```sh
EPOCHGRID_RELEASE_BIN_DIR="$BUNDLE/bin" scripts/dev/with-test-keyring.sh python3 scripts/dev/check-compatibility.py --live
python3 scripts/dev/check-compatibility.py --image "$IMAGE" --fixture "$FIXTURE"
```

The initial R1 checker predicted sidecar checks from a pre-validation directory
listing and failed. Both binaries created WAL and SHM bookkeeping during
[inspection](operator/validation.md). Comparing the actual report against the
captured report resolved the discrepancy. The first Docker attempt could not use
the disposable host keyring. A separate offline Ubuntu helper supplied a working
session through its bus socket. Direct host-session integration remains unverified.

The CI harness checks the inventory. Native unit and keyring phases and the
bundle and image smoke phases include the corresponding regressions. [PR #42 CI](https://github.com/epochgrid/epochgrid/actions/runs/49959827324)
passed the native, bundle and image checks before merge at `26e2f43`.
This PR run does not count toward the M35 cold sample. No old home was opened by a newer binary. These checks
do not establish an upgrade path, externally signed operator-JWT operation,
online readiness, mixed-version interoperability or split-role compatibility.


## Status report v1

The [three synthetic snapshots](../crates/epochgrid-service/src/status-v1.json)
follow the engineering.2 diagnostic structures at `5215927`. They were written
from the source contract. They are not live output captured from a deployment.
The focused compatibility gate compares the current service's JSON against
these fixtures and reads them back through the versioned report parser.
A fixed instance ID and relative clock keep the observations repeatable.

| Situation | Role | Readiness | Exit |
| --- | --- | --- | --- |
| Reconciliation complete, awaiting worker | Authority | `not_ready` | 1 |
| Live worker, fresh audit sample | Control | `ready` | 0 |
| Authority unavailable | Control | `unknown` | 2 |

Control snapshots omit authority capacity. The unknown result has no live
observations. See [operational diagnostics](operator/diagnostics.md) for
the limits of readiness and the separate online validation procedure.
