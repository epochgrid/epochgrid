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
