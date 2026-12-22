# EpochGrid prereleases and consumer verification

Milestone 34 supplies a manually invoked release path for Ubuntu 24.04 x86-64.
See the [roadmap](../milestones.md) for actual hosted acceptance. An engineering
prerelease is not an alpha readiness declaration. Live typing remains deferred and shared keyring reliability is tracked under
[TD-003](../technical-debt.md). The M35 short-lease regression sample passed.
Use the default lease for evaluation. Dynamic attachments remain excluded.

## Review and prepare a release

The workspace prerelease version, Cargo lockfile, binaries, bundle and image must
agree. Version changes are reviewed source changes; promotion never stamps or
rebuilds binaries. The workspace targets `0.1.0-alpha.1`. The independent
walkthrough continues to use published engineering.3. An alpha rehearsal
requires a current assessment even when publication is disabled. The [2026-12-14 hosted rehearsal](../archive/milestone-34-hosted-rehearsal.json)
for `8fa046d` recorded 22 Rust/native matches and 34 combined image matches.
Those counts predate the scratch runtime and SQLCipher updates. The
[current source review](../release-review.json) records automated applicability
decisions for SQLite 3.54.1 and the native source digests. Compare fresh hosted
scans and source hashes before publication. Do not roll the date forward
without reassessment. The [earlier local scan](../archive/milestone-34-local-scan.json)
applies only to its own build. No stable release,
`latest`, moving major/minor alias or alternative platform is supported.

The workflow `.github/workflows/release.yaml` accepts manual dispatch on protected
main only. The dispatch SHA selects both source and workflow. Rehearsal uses the
same CI workflow as PR qualification: native regression, five extracted-bundle
suites, five image suites and the separate-role boundary proof must all pass.
Every report is checked against that source and the appropriate payload hash.
A failed, skipped, cancelled, missing or foreign report blocks progress.

First dispatch with `mode=rehearse` and the exact workspace version. This path
has read-only repository credentials. It builds the bundle and image once,
assembles sanitized qualification reports, generates SPDX inventories, scans them
with pinned Grype 0.124.0 and retains `release-proposal-SHA-ATTEMPT` for seven days.
`PROPOSAL.json` has no registry digest and is deliberately not a signed release
manifest. Rehearsal never creates registry tags, Git tags or Releases.

Consumer verification can reconstruct historical Grype 0.121.3 evidence
for engineering.3. New assembly and signing require 0.124.0. Both inventories
must use the same scanner version. Keep the verifier and tool installer
from the same reviewed checkout.

Inspect both vulnerability scan files and the inventory, including build-only
Rust dependencies and the separately recorded SQLCipher, SQLite, OpenSSL and
ring-vendored native source. Scanner coverage is not proof of absence of native
vulnerabilities; review nested native components explicitly. SPDX schema validation
checks structure, while the manifest binds the inventories to the exact archive
and image config ID. The final registry digest is separately bound to that config.

Place reviewed dispositions in `docs/release-review.json` through normal source
review. The schema is:

```json
{
  "schema": 1,
  "reviewed_on": "YYYY-MM-DD",
  "reviewer": "reviewer identity",
  "native_review": [
    {
      "name": "SQLCipher",
      "version": "exact inventory version",
      "source_sha256": "exact inventory source hash",
      "rationale": "Native vulnerability review evidence"
    }
  ],
  "dispositions": [
    {
      "id": "CVE identifier from scan",
      "package": "exact scanned package name",
      "version": "exact scanned package version",
      "decision": "not-affected",
      "rationale": "Evidence supporting this decision"
    }
  ]
}
```

Use `accepted-risk` only with a concrete reviewed rationale. The review must be
no older than seven days at finalization. Its finding set must exactly match the
fresh scans; new, removed, duplicate or unreviewed findings block publication.
An empty disposition list is valid only when both scans contain no findings.
`native_review` must cover every recorded native component, version and source
hash, including SQLite, OpenSSL and ring-vendored crypto as well as SQLCipher.
Do not copy the example into main as a claim that a review has occurred.

## Required hosted settings

Before publishing, an administrator must configure and verify:

- Public repository `epochgrid/epochgrid`, stable repository ID `1360374944`,
  protected default branch `main`, and reviewed release code on that branch.
- A `release` environment restricted to protected branches. Any additional
  organization-configured environment reviewer rules remain enforced by GitHub.
- Immutable GitHub Releases enabled.
- A short-lived, repository-scoped `RELEASE_SETTINGS_TOKEN` secret with
  administration-read permission, supplied before publication dispatch. It is
  used only for the immutable-release settings GET; writes still use the
  job-scoped `GITHUB_TOKEN`. Do not provision a long-lived PAT or a signing key.
  Use a short-lived GitHub App installation token with enough remaining lifetime
  for the run; expiration fails closed. Rehearsal needs no settings credential.
- Public GHCR package `ghcr.io/epochgrid/epochgrid`, owned by epochgrid, linked
  to this repository, with Actions push/read access; milestone 33's candidate
  transport round trip must already be qualified.
- GitHub artifact attestations available for the repository and the intended
  Actions token scopes permitted by repository/organization policy.

The workflow checks these settings and fails rather than changing them.
GitHub's [immutable-release settings endpoint](https://docs.github.com/en/rest/repos/repos#check-if-immutable-releases-are-enabled-for-a-repository)
requires administration-read access, which is unavailable through ordinary
`GITHUB_TOKEN` workflow permissions. This is why the separate read-only credential
is required. Its value is never written into evidence or used for publishing. Refresh the installation token immediately before publication
and confirm that the protected environment can read the secret.
Initial milestone 34 automation supports public distribution only.

After reviewing rehearsal evidence and settings, explicitly dispatch `mode=publish`
with `confirm_public_distribution=true`. Alpha also requires
`confirm_alpha_acceptance=true`. This manual acknowledgment records the
dispatcher's decision. Check the [acceptance record](../alpha-candidate.md)
and obtain explicit publication approval first. This rebuilds and requalifies the selected
main SHA in that publication run; it does not consume arbitrary prior artifacts.
Within the run, qualified bytes are only transported and promoted. Protected jobs
push the unique candidate tag, verify its digest on a fresh runner, sign archive,
image digest and release metadata, create a draft and download every asset again.
[GitHub restricts draft listing to push access](https://docs.github.com/en/rest/releases/releases#list-releases).
The protected draft job checks ownership and every downloaded digest, then
transfers the downloaded files to a fresh read-only runner for comparison
with the signed inventory and execution. The publisher downloads and
verifies again immediately before promotion. Only read-only consumer jobs run
the downloaded binaries and image for help/version checks. Native smoke tests
receive a minimal environment without runner tokens. The publishing job rechecks
signatures and payload hashes, publishes the immutable prerelease and checks
public asset retrieval. A separate read-only job repeats consumer verification. A final signed distribution receipt is persisted in GHCR
and checked through the consumer policy, so that evidence survives Actions artifact
expiry. The release run is incomplete until this receipt verifies. No publish job compiles or repackages application bytes.

Only attestation jobs receive OIDC/attestation write permissions, only image
publication receives package write, and only draft/release jobs receive contents
write. PR jobs remain read-only. Publication is serialized and never cancelled
by another release dispatch.

## Verify as a consumer

Use a trusted checkout of the verification scripts (review its revision separately
from the downloaded release). Python 3.11+, `jsonschema`, GNU `readelf`/binutils and
GitHub CLI 2.108.0 are required. The checksum-pinned installer can install `gh`
into a new private directory. Run from the trusted checkout on the verifier.

```sh
umask 077
WORK=$(mktemp -d)
python3 scripts/release/install-tools.py --output "$WORK/tools" gh
export PATH="$WORK/tools:$PATH"
ASSETS="$WORK/assets"
mkdir "$ASSETS"
```

### Verify a published alpha

Only after publication, select the immutable release and independently confirm
its full source commit and tag. Download the attached assets into the empty
directory above. Skip the autogenerated source archives. For alpha.1 use
the following commands with the reviewed 40-character commit in `SOURCE_SHA`.

```sh
RELEASE="$ASSETS/RELEASE.json"
sha256sum "$RELEASE" "$ASSETS"/*.tar.gz
python3 scripts/release/verify-release.py --anonymous \
  --assets "$ASSETS" --commit "${SOURCE_SHA:?set the reviewed commit}" --version 0.1.0-alpha.1
```

Require exit zero. Match both checksums and the verified registry digest
against the announcement. Use the verified release for every role. The
engineering.3 identifiers below apply only to the independent walkthrough.

### Download engineering.3 for independent review

Download all 27 attached files from the
[engineering.3 release](https://github.com/epochgrid/epochgrid/releases/tag/v0.1.0-engineering.3)
into `$ASSETS` using a browser. Skip GitHub's two autogenerated source archives.
Keep filenames unchanged. If already signed in, use
`gh release download v0.1.0-engineering.3 --repo epochgrid/epochgrid --dir "$ASSETS"`
instead. Keep the directory private. Do not run downloaded binaries before
verification.

### Expected engineering.3 identifiers

Use the release source commit below even if the documentation checkout is newer.
Compare these values from your independently reviewed guide with the announcement
where available and the verified manifest. The immutable engineering.3 announcement
predates visible image digests. The verified manifest authenticates the archive
and image selection. A checksum read only from a download cannot establish trust.

| Object | Expected value |
| --- | --- |
| Source commit | `6cad24b7b72073abe5abff4b7bba4fa5a7d421a0` |
| RELEASE.json SHA-256 | `3446f7022c75b64b23db7bbb7e6ef4c9ddc01c33a3b1998bdeab1554cfb003f9` |
| Linux archive SHA-256 | `1c2dfc04ba59a5d6c5b3809cc695687089305f74c08301fb3967926ff5daaa3f` |
| GHCR manifest | `sha256:64d14db602b81fdd901c4eeecc0f15ddf94ea3906c3287fc46507ca1f68da03a` |
| Image configuration | `sha256:81cfcec193185d1163bbf01457e220cfc7ad79403b6ad938381a2e707fc8dac3` |

### Verify without a GitHub account

Use the updated scripts in the reviewed documentation checkout. The script
inside the older release source lacks `--anonymous`. This option fetches
public attestation bundles over HTTPS into a private temporary directory.
The pinned CLI verifies them using the same trust roots and policy. Network
access to GitHub, the trust services and public GHCR is required.

```sh
RELEASE="$ASSETS/RELEASE.json"
SOURCE_SHA=6cad24b7b72073abe5abff4b7bba4fa5a7d421a0
sha256sum "$RELEASE" "$ASSETS"/*.tar.gz
python3 scripts/release/verify-release.py --anonymous \
  --assets "$ASSETS" --commit "$SOURCE_SHA" --version 0.1.0-engineering.3
```

Require exit zero and `Release signatures, policy and bundle integrity verified`.
Stop on a mismatch or missing proof. On a public API rate limit, wait or use
authenticated verification. Never substitute an unsigned checksum for this step.
Keep `$RELEASE` for preflight and the worksheet.

### Verify with a GitHub account

Run `gh auth status --hostname github.com` first. If needed, sign in on the
verifier using `gh auth login --hostname github.com` with ordinary read access.
Repeat the command above without `--anonymous`. Exit 4 from the underlying
CLI indicates missing authentication. No publisher keys are needed.

### What verification covers

The verifier first authenticates `RELEASE.json`, then reads it. It requires the
expected repository ID, issuer, protected-main source ref, workflow/source SHA,
GitHub-hosted runner, predicate type, subject digest and original signing run.
It checks signed bundle/image provenance, the durable immutable-distribution
receipt, asset hashes, qualification reports,
SPDX subjects and extracted bundle metadata. Both Grype reports must be
included in the authenticated manifest and match the exact SPDX file hashes.
The verifier reconstructs the finding count and requires a disposition for
every distinct advisory, package and version, plus matching native source hashes.
It evaluates database freshness at scan time and the review date against the
latest scan. The signing job also checks freshness at signing and compares the
review with the selected source revision. A historical pass does not cover
advisories disclosed since publication. Read the accepted risks and rescan both
inventories before deploying an older build.

A private GHCR candidate and its pull receipt establish registry transport only.
Recipients should wait for the signed release and the immutable distribution
attestation. On supported Linux, `--execute`
also checks both verified executables' help/version. Failure is nonzero; never
bypass a failed policy check with an unsigned checksum file.

Deploy images by the verified registry digest in `RELEASE.json`, not merely by
the version tag. Registry manifest digest, image config ID and Docker-save
transport checksum are distinct identities. Signature bundles are durable release
assets; offline trust-root distribution is outside the initial supported contract.
The consumer policy follows the [GitHub CLI attestation interface](https://cli.github.com/manual/gh_attestation_verify).

## Partial failure and withdrawal

GitHub and GHCR publication are not atomic. A failure can leave a candidate,
version tag or incomplete draft. The process never deletes released bytes, moves
a Git tag, overwrites an asset or rebuilds under an already claimed version.
Preserve failed Actions logs and artifacts before their seven-day expiry.

At dispatch, `allow_same_run_resume=true` explicitly permits failed draft/publish
job reruns to resume; it defaults to false. Re-run failed jobs only, preserving the
signed artifact from the original attempt. Candidate/attestation-stage recovery
requires a fresh run and, if a release version was claimed, a new version.
The publisher exposes an explicit `--resume` mode for the same run/source and
already signed bytes. It authenticates the manifest and the draft's run record,
checks the exact Git commit and hashes every existing remote asset before adding
missing assets. It refuses an unowned tag, another run's record, changed content,
partial-upload placeholders or missing/expired evidence. A tag created before a
lost response, without a matching authenticated draft, cannot safely resume:
leave evidence intact and use a new reviewed version and complete run. Full-job
reruns that rebuild artifacts are not a safe way to recover a claimed version.

If a released artifact is bad, publish an advisory/withdrawal notice and select a
previously verified digest. Do not replace immutable release assets or silently
move tags. Binary rollback does not establish database schema downgrade support;
preserve operator homes/keyrings and follow the existing migration and recovery
contracts. A new release must have a new version and fresh qualification.
