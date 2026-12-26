# EpochGrid

[![CI](https://github.com/epochgrid/epochgrid/actions/workflows/ci.yaml/badge.svg?event=pull_request)](https://github.com/epochgrid/epochgrid/actions/workflows/ci.yaml)
[![Rust toolchain](https://img.shields.io/badge/Rust-1.98.1-orange?logo=rust)](rust-toolchain.toml)
[![License: MPL 2.0](https://img.shields.io/badge/License-MPL_2.0-blue.svg)](LICENSE)

EpochGrid is an end-to-end encrypted group messaging system written in Rust.
Chat in a terminal or script the CLI. Each device keeps its own history and
catches up on missed messages when it reconnects.

**Unaudited development software. Do not use for sensitive or production communications.**

## Try EpochGrid

- **[Run a local chat](#local-development)** to exchange messages between Alice
  and Bob on one Linux machine. The demo builds from source and starts a
  loopback-only NATS broker with static credentials.
- **[Test an operator deployment](#test-an-operator-deployment)** to evaluate
  the signed Linux bundle or container with your own NATS broker.

## Local development

### 1. Prepare three terminals

Use Linux with an [unlocked Secret Service keyring](docs/secret-storage.md).
Install Git, rustup, a C toolchain, make, Perl, Docker Engine with Compose v2,
Bash, Python 3, OpenSSL, curl, tar and sha256sum.

Clone once in terminal 1.

```bash
git clone https://github.com/epochgrid/epochgrid.git
cd epochgrid
```

Open terminals 2 and 3 in the same repository directory. Use the same Linux
login and keyring session. Run this block in **all three terminals**.

```bash
export EPOCHGRID_PROFILE=development
export EPOCHGRID_NATS_URL=nats://127.0.0.1:4222
unset EPOCHGRID_TLS_CA_PATH EPOCHGRID_TLS_FIRST EPOCHGRID_TLS_MIN_VERSION
```

### 2. Start the broker and backend

In **terminal 1**, build the binaries, create the demo identities and start
NATS. Leave the backend running.

```bash
./scripts/dev/bootstrap-nats.sh && python3 scripts/dev/wait-nats.py && \
  ./target/debug/epochgrid-service --dev-static
```

### 3. Create a channel and connect both clients

In **terminal 2**, register both devices, create the channel, invite Bob
and accept as Bob. Then open Alice’s client.

```bash
./scripts/dev/create-alice.sh
./scripts/dev/create-bob.sh
./target/debug/epochgrid --home .dev/alice channel create engineering
./target/debug/epochgrid --home .dev/alice channel invite engineering bob
./target/debug/epochgrid --home .dev/bob channel join --from alice
./target/debug/epochgrid --home .dev/alice tui
```

In **terminal 3**, open Bob’s client.

```bash
./target/debug/epochgrid --home .dev/bob tui
```

### 4. Test messaging and offline delivery

1. In `engineering`, type a message as Alice and press Enter. Reply as Bob.
   Both clients should show both messages.
2. Enter `/quit` as Bob. Send another message as Alice, then rerun Bob’s
   `tui` command. The missed message should appear once.

Use `/help` for [terminal controls](docs/tui.md). Run one client per device
home. Keep `.dev/`, the keyring and NATS data for [restarts](docs/recovery.md).

## Test an operator deployment

On disposable Ubuntu 24.04 x86-64 hosts, choose the
[Linux bundle](docs/operator/linux-artifacts.md) or [container](docs/operator/containers.md)
from [engineering.3](https://github.com/epochgrid/epochgrid/releases/tag/v0.1.0-engineering.3).
[Verify the release](docs/operator/releases.md#verify-as-a-consumer), then
follow the [first-run guide](docs/operator/first-run.md) with fresh homes
and [operator-managed NATS](docs/operator/byo-nats.md). Application hosts
need no source checkout.

## How encryption works

Clients use OpenMLS to implement Messaging Layer Security (MLS). They encrypt
messages before sending them to NATS. The broker
sees routing metadata. Invited service participants can read group messages.
[Verify device fingerprints](docs/device-verification.md) over an independent
channel. SQLCipher protects local history and private state with keys held
in Linux Secret Service.

[Architecture](docs/architecture.md) · [Threat model](docs/threat-model.md) ·
[MLS implementation profile and test evidence](docs/mls-profile.md)

## Documentation

[Website](https://epochgrid.org) · [All guides](docs/README.md) ·
[Roadmap](docs/milestones.md) · [Known limitations](docs/technical-debt.md)

## Contributing

[Open an issue](https://github.com/epochgrid/epochgrid/issues/new/choose) or
pick a [community ticket](https://github.com/orgs/epochgrid/projects/1/views/2)
and comment before starting. See [Contributing](CONTRIBUTING.md) for setup
and [development checks](docs/development.md). Report vulnerabilities
[privately](SECURITY.md).

## License

Copyright (c) 2026 EpochGrid contributors

EpochGrid source code is licensed under the [Mozilla Public License 2.0](LICENSE)
(`MPL-2.0`). This Source Code Form is subject to the terms of the Mozilla
Public License, v. 2.0. If a copy of the MPL was not distributed with this
file, You can obtain one at https://mozilla.org/MPL/2.0/.

This notice covers first-party source throughout this repository. Vendored
code and other third-party material retain their own licenses. Previously
distributed MIT releases, including `v0.1.0-engineering.2`, retain their
original terms. See the [original notice](scripts/release/licenses/epochgrid-mit.txt).
