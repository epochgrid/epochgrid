# Installation rehearsals

## Engineering.3

See the [verified installation and restart record](../archive/m38-engineering-3.md).
On the verifier use the current development helper after
[consumer verification](releases.md#verify-as-a-consumer) and
[extraction](linux-artifacts.md#verify-extract-and-install). Set `BUNDLE`
to the extracted directory and `RELEASE` to the authenticated RELEASE.json.
The helper compares BUILD.json and both binary hashes against that manifest
before starting the disposable Ubuntu container. It requires the cached
Ubuntu base listed below. Run from the development checkout on the verifier.

```sh
python3 scripts/dev/rehearse-install.py "$BUNDLE" --release "$RELEASE" \
  --commit 6cad24b7b72073abe5abff4b7bba4fa5a7d421a0
```

## Engineering.2 installation rehearsal

On 2026-12-15 (US Eastern) the local rehearsal used cached assets from
[release run 49672204618](https://github.com/epochgrid/epochgrid/actions/runs/49672204618)
at revision `5215927a849a2ccc1f0ee91a829a1e2605bda710`. Both formats
reported `0.1.0-engineering.2` for both executables.

| Check | Observation |
| --- | --- |
| [Linux bundle](linux-artifacts.md) | SHA-256 `ff8de40795e945de815f2132b639dcea4dcbb2850213c04c040f7812425b6210` passed the matching revision's extractor with the full commit and candidate check. |
| Native install | Ubuntu 24.04.5 LTS qualification container, UID 1000, network off, read-only root and temporary writable home. Installed from and into paths containing spaces. Both help screens and enrollment, restore and service status help opened. Only the two binaries appeared as files under the new home. |
| [GHCR image](containers.md) | Cached `ghcr.io/epochgrid/epochgrid@sha256:2a8f87c8f164f559dce80582be97ab2d2a558bc341523c4079d9ca7040114bb1` contained the expected configuration blob. Both entrypoints returned help and versions with a read-only root and no network. |
| [Recovery](backup.md) | On the development host the extracted client and local debug build each exported a synthetic identity and restored it after the original disposable keyring exited. Both matched the device fingerprint and reported messaging disabled with the production profile. |

For a repeat, start with [consumer verification](releases.md#verify-as-a-consumer).
Use the announced digest independently of this record. Follow the linked
installation procedures, then run the [walkthrough](first-run.md). Developers
can repeat the offline recovery subset from the repository root with
`bash scripts/dev/rehearse-recovery.sh "/absolute/path/to/verified/bin/epochgrid"`.
It requires the host test keyring tools and creates a synthetic local identity
without enrollment. It does not access a deployed broker.

## Repeat the minimal Ubuntu install

A second run used stock Ubuntu 24.04.5 amd64 with no additional packages,
UID 1000, networking disabled and a read-only root. Both version checks,
both top-level help screens and 16 first-run subcommand help screens passed.
No additional files appeared under the temporary home. This checks executable
startup and command availability. It does not exercise keyring access, TLS,
enrollment or delivery.

After consumer verification and extraction, run from the repository root
with Python 3.11+ and Docker. Cache the pinned Ubuntu image first if needed.
The script checks the revision and binary hashes against the verified
inventory. Keep the extracted directory unchanged after verification.

```sh
docker pull ubuntu:24.04@sha256:fe81560990fae86dc4743202b2cb4d3df98d0bcf949173cecef15ce1127ef852
python3 scripts/dev/rehearse-install.py "/path/to/new extracted bundle" \
  --release "/path/to/verified/RELEASE.json" \
  --commit 5215927a849a2ccc1f0ee91a829a1e2605bda710
```

## Independent review still required

Neither format has completed an independent first run in
this rehearsal. No live role provisioning, broker restore or alpha acceptance
is implied. Repeat on fresh hosts with an unfamiliar operator for each format.

Record the artifact and documentation revisions, verified digests, OS,
format, authorization mode, replica count and reviewer role once per run.
Use one row per attempt from [FR-01–06](../milestone-37-plan.md) and
[OP-01–06](../milestone-38-plan.md). Keep failed attempts alongside retries.
Omit credentials, private paths, identities, message contents and raw logs.

| Exercise | Elapsed time | Expected result | Observed result | Undocumented step or blocker | Follow-up and retest |
| --- | --- | --- | --- | --- | --- |
| | | | | | |
