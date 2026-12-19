# Release maintenance and engineering.3 consumer checks

On 2026-12-19 UTC the public engineering.3 prerelease remained immutable.
All 27 newly downloaded assets matched the [previously verified copies](m38-engineering-3.md).
A Docker pull with an empty configuration and anonymous registry requests
for the version tag and digest resolved to the published manifest. The
downloaded config blob matched the signed config ID.

GitHub CLI 2.108.0 verified the release metadata, archive and image provenance,
and immutable distribution attestation against the original commit and
publishing workflow. The consumer checker also validated both SPDX subjects,
reconstructed the original review and executed the verified help/version checks.

## Scanner results

Grype 0.124.0 with database build `2026-12-18T06:20:06Z` scanned the two
authenticated SPDX inventories. The image scan used Ubuntu 24.04. Each
reported the same four SQLite 3.54.1 matches. The distinct set and native
component hashes matched the [recorded review](../release-review.json).
These are prior applicability decisions. Rescanning does not extend their
seven-day publication window.

| Scanner ID | Severity | Recorded reason for not-affected decision |
| --- | --- | --- |
| BIT-sqlite-2025-6965 | High | Aggregate-term correction in 3.50.2 |
| BIT-sqlite-2026-119586 | High | CLI recovery operation absent from the shipped runtime |
| BIT-sqlite-2024-0232 | Medium | JSON parser correction in 3.43.2 |
| BIT-sqlite-2025-29088 | Medium | Lookaside correction in 3.49.1 |

## Maintenance scope

Reviewed the upstream action metadata and pinned checkout, cache, upload,
download and attest to full commits using Node 24. The two provenance steps
use [actions/attest](https://github.com/actions/attest) directly with the
default provenance predicate. The custom release and distribution predicates
remain explicit. Registry attestation upload stays enabled without requesting
additional storage-record permissions. The download action defaults to an
error on artifact digest mismatch.

Verified both Linux tool archives against upstream checksums. Refreshed the
Ubuntu 24.04 amd64 base for qualification, installation testing and the
dependency stage. The final runtime still uses scratch. The base reports
libc6 2.39-0ubuntu8.13 and libgcc-s1 14.2.0-4ubuntu2~24.04.2, matching the
published runtime. Check the actual package inventory after every build.

A Cargo dry run proposed 137 package changes including OpenSSL 3.6 to 4.1,
OpenMLS and Tokio changes. The application lockfile remains frozen for the
ongoing operator reviews. No new publication was requested. A read-only
rehearsal exercises build and scan paths. New signature creation and registry
attestation upload require a separately authorized publication.

## Hosted follow-up

[First rehearsal](https://github.com/epochgrid/epochgrid/actions/runs/50431853624)
passed qualification but the new artifact action flattened the single gate
download. [PR 53](https://github.com/epochgrid/epochgrid/pull/53) selects
the exact artifact and path and compares restored bytes on every full CI run.
The [first PR attempt](https://github.com/epochgrid/epochgrid/actions/runs/50433358942/attempts/1)
had a configuration/R3 authority exit before readiness and a TUI timeout
waiting for Bob's message on both Alice devices. The unchanged failed-job
rerun passed. Root causes remain open for post-alpha reliability work.

[Second rehearsal](https://github.com/epochgrid/epochgrid/actions/runs/50435675065)
stopped at qualification. Both JWT/R3 artifact suites received JetStream
10039 around the first separate-tenant setup. The native case passed.
The fixture now checks JetStream account readiness on every broker before
creating the retained tenant's stream. The first errors lacked operation
context, so the precise cause is uncertain. Stream creation still runs
once and failure blocks the release.
