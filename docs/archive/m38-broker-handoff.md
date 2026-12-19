# Engineering.3 broker handoff and retirement

Engineering rehearsal by Codex on December 18 local time (December 19 UTC).
The [distribution record](m38-engineering-3.md#distribution) identifies the
signed engineering.3 artifacts from `6cad24b7b72073abe5abff4b7bba4fa5a7d421a0`.
Guide baseline `93e81e72402f3af180da736d934cae9b1cfb8300` with the corrections
in this revision. Independent reviewers record their own revisions and outcomes.

## Method

The registration test harness in this revision drove the verified extracted
bundle binaries and the registry image pinned by manifest digest. The local
driver checked both binary hashes and the image's embedded build manifest,
then used the isolated Ubuntu 24.04 qualification environment with separate
role accounts and temporary keyrings. The local Docker engine identified the
pulled image by its registry digest. Rehearsal used fresh synthetic operator
credentials, TLS NATS 2.14.5 and independent broker processes for R3.
The engineering harness acted as both broker operator and application
operator. This does not establish independent usability or host-level HA.

The [attempts](m38-broker-attempts.json) include UTC starts, elapsed seconds
and the local test executable SHA-256. The executable is a test tool built
separately from the released applications. The [BYO tests](../../crates/epochgrid-service/tests/byo_nats/mod.rs)
also exercise these assertions against future CI builds.

## Checks required in each passing case

- OP-02 used the generated configuration or the operator-JWT delegation,
  resolver and signed service user. The application account's five resources
  matched the manifest. R3 required a leader and current replicas at handoff.
- Both roles started with overlapping trust against the original server leaf.
  After stopping control and authority, the operator replaced the leaf using
  the existing server key and a second root. Route trust remained unchanged.
  A fresh new-root connection succeeded per endpoint. With roles restarted,
  old-only registration failed and overlap registration succeeded on each.
  After retiring the original root, online validation, retained history and
  new message delivery succeeded.
- OP-06 required an authorization violation on a fresh connection with the
  revoked device key at each endpoint and successful retained registration.
  Transport failure cannot satisfy the denial check.
- The fixture stopped control then authority and required a clean authority
  exit. The application account inventory went from five streams to zero.
  A new connection to a separate account read its pre-existing marker from
  its own identically named CHAT stream, wrote the next sequence and read it
  back. This check preceded disposal of the entire synthetic broker.
- Disposable containers, homes, temporary keys, exports and broker files
  belonged to the isolated fixtures. Sanitized receipts are retained outside
  those fixtures. No production tenant, deletion policy or physical erasure
  was tested. See also the [retained audit checks](m38-operator-exercises.md).

## Earlier attempts

The first JWT/R1 bundle attempt registered immediately after broker reload.
The broker logged disconnects and the client reported `no responders`.
The corrected planned interruption restores both roles under overlap trust
before admitting clients. The result makes no uninterrupted reload claim.

The first image driver supplied a repository-qualified reference to a fixture
that requires a bare SHA-256 ID. It stopped before launching the application.
The corrected driver verified that Docker resolves the bare digest to the
expected image ID.
