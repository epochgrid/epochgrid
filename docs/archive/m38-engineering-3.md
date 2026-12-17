# Engineering.3 installation and restart observations

Automated operator rehearsal on 2026-12-17 UTC using the [published release](https://github.com/epochgrid/epochgrid/releases/tag/v0.1.0-engineering.3)
and [guide revision](https://github.com/epochgrid/epochgrid/blob/6cad24b7b72073abe5abff4b7bba4fa5a7d421a0/docs/operator/routine-restart.md)
`6cad24b7b72073abe5abff4b7bba4fa5a7d421a0`. Independent M37 review is
asynchronous. These results cover parts of OP-01 and OP-02 only.

## Distribution

The [rehearsal](https://github.com/epochgrid/epochgrid/actions/runs/50140762378)
and [publication](https://github.com/epochgrid/epochgrid/actions/runs/50143721166)
passed. The consumer verifier checked the downloaded manifest, signatures,
attestations, provenance, assessment and distribution proof. All 27 downloaded
files matched the immutable prerelease assets. Anonymous GHCR requests for
the tag and digest returned the same manifest. The configuration blob from
the pulled image matched the signed config ID.

| Object | SHA-256 |
| --- | --- |
| Archive | `1c2dfc04ba59a5d6c5b3809cc695687089305f74c08301fb3967926ff5daaa3f` |
| Registry manifest | `64d14db602b81fdd901c4eeecc0f15ddf94ea3906c3287fc46507ca1f68da03a` |
| Image configuration | `81cfcec193185d1163bbf01457e220cfc7ad79403b6ad938381a2e707fc8dac3` |

The verifier rejected a temporary archive copy with one changed byte before
creating the extraction destination. Both executables reported the expected
version in each format. The extracted bundle passed the clean Ubuntu 24.04.5
x86-64 install and help checks. The updated development helper repeated
this check against the authenticated manifest after the release.

## Same-build maintenance window

A temporary driver adapted the [role fixture](../../scripts/release/prove-image-boundary.py)
to the published formats on an isolated Docker network with production TLS,
NATS 2.14.5, configuration mode and R1. The extracted binaries ran on Ubuntu
24.04.5. The GHCR image ran by digest. Authority, control and two clients
used four non-root UIDs and separate homes and Secret Service sessions.

| Format | Start UTC | Total seconds | Restart to observed readiness in seconds |
| --- | --- | ---: | ---: |
| Bundle | 20:17:14 | 25.100 | 1.338 |
| Image | 20:17:39 | 25.063 | 1.369 |

Both runs passed unchanged inventory preflight. Control stopped before
authority via SIGINT. Both exited zero. Offline checks passed before
authority reconciliation and worker startup. Both roles returned status
and online validation exit zero, with a new authority instance. The two
fingerprints and three original messages survived. Bob saw two further
messages in order exactly once on each of two launches. His reply brought
both histories to six messages with one copy each. An unrelated client trust
store prevented verification. Restoring trust preserved identity and history.

The broker stayed online. This exercise did not rotate the broker certificate,
simulate a storage outage, or establish service-level performance guarantees.
Repeat [the procedure](../operator/routine-restart.md) with independent
operators and retain their observations separately.
