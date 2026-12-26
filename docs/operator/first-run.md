# First run with an operator-managed broker

Use this walkthrough for a **disposable qualification deployment**. It has
not yet passed independent first-run review. A public GHCR candidate tag is
insufficient to start a trusted installation. For this review select `v0.1.0-engineering.3` from
[GitHub Releases](https://github.com/epochgrid/epochgrid/releases).
Stop if the signed release is unavailable. Start with fresh homes and a
new worksheet. Keep engineering.2 observations separate.
Use the [expected identifiers](releases.md#expected-engineering3-identifiers)
from an independently reviewed copy of these guides. Keep the release source
SHA separate from the documentation SHA. A public reviewer can
[verify without logging in](releases.md#verify-without-a-github-account).

## Role index

This walkthrough uses several roles. Find your role here, then follow the linked sections in order.

| Role | What they do | Sections |
| --- | --- | --- |
| Verifier | Verifies the signed release and runs deployment preflight before any homes are opened. | [1. Prepare the installation](#1-prepare-the-installation), [6. Record the outcome](#6-record-the-outcome) |
| Broker operator | Provides the NATS broker with TLS and JetStream and agrees the broker mode before state is created. | [1. Prepare the installation](#1-prepare-the-installation), [byo-nats.md](byo-nats.md), [2. Establish the backend](#2-establish-the-backend) |
| Authority | Holds the authority account and state on the target host. Never share its session bus or state with clients. | [1. Prepare the installation](#1-prepare-the-installation), [2. Establish the backend](#2-establish-the-backend), [3. Enroll and verify two clients](#3-enroll-and-verify-two-clients) |
| Control | Holds the separate control account on the target host, with its own unlocked Secret Service session. | [1. Prepare the installation](#1-prepare-the-installation), [2. Establish the backend](#2-establish-the-backend) |
| Clients (Alice and Bob) | The two example clients, kept in Alice, Bob order for digests and enrollment. | [1. Prepare the installation](#1-prepare-the-installation), [3. Enroll and verify two clients](#3-enroll-and-verify-two-clients), [4. Exchange and recover messages](#4-exchange-and-recover-messages) |
| Disposable recovery client | A throwaway client used only to rehearse recovery, then discarded. | [recovery.md](../recovery.md), [encrypted-recovery.md](../encrypted-recovery.md), [5. Rehearse administrative recovery](#5-rehearse-administrative-recovery) |
| Administrator | Assigned to `FR-01.sessions` in `scripts/release/first_run.py`. | [Check each terminal before setup](#check-each-terminal-before-setup) |

## 1. Prepare the installation

On the verifier, time [consumer verification](releases.md#verify-as-a-consumer)
using a separately trusted copy of the release tools. Keep a private note of
this time and any interruptions. Once the manifest is verified, prepare the
[worksheet](../milestone-37-plan.md#review-worksheet) and time each observation
individually. Preserve earlier attempts. Start a new worksheet if the guide
revision changes.

Transfer only verified application bytes and expected digests to the target
hosts. Export the operator guides and `compose.runtime.yaml` for offline use.
The application hosts need no compiler or source checkout.

Run [deployment preflight](../compatibility.md#deployment-preflight) on the
verifier before opening any homes. Supply the separately observed digest for
each role, keeping clients in Alice, Bob order. Save a private record per
deployment. Before any restart, including after an interrupted startup, use
`--previous` with that record. Stop on any difference. A matching version
string alone cannot identify the build.

Use Ubuntu 24.04 x86-64 with separate authority and control Linux accounts
on one host. Provide independent [unlocked Secret Service sessions](../secret-storage.md)
for both roles and each client. Never share a session bus between accounts.
Use NATS 2.14.5 with TLS and JetStream. Agree on configuration or operator-JWT
mode and R1 or R3 with the [broker operator](byo-nats.md) before creating state.

- For the [Linux bundle](linux-artifacts.md#verify-extract-and-install), install
  both verified binaries. Confirm both `--version` values match the announcement.
- For [containers](containers.md#provision-and-run-with-compose), pin the verified
  registry digest. Follow the separate mounts and UID instructions for each
  command. The scratch image has no shell. Never mount the Docker socket or
  the authority state in a client or worker container.

The examples below show native invocations. For containers use the
[Compose startup sequence](containers.md#provision-and-run-with-compose).
For a new client, use the [client container command](containers.md#audit-upgrades-and-optional-client)
with `-i` in place of `-it` for enrollment. Replace the final `tui` argument
with `identity enroll --device laptop < "$TOKEN_FILE"`. The redirection is
on the client host. Keep the same mounts, UID, TLS endpoint and image digest
for subsequent client commands. Restore `-it` for interactive chat.

For the commands below set `SERVER` to the TLS URL, including the correct
certificate hostname. Set `EPOCHGRID_PROFILE=production` and follow the
[TLS settings](tls.md) for all processes. Each path variable refers to a
private absolute path as seen by the selected account or container.

### Check each terminal before setup

In each native terminal, replace the example hostname with the broker's
certificate name and use the port supplied by the operator. Set the same
environment in the service supervisor. Shell variables from a different
login session will not carry over.

```sh
export EPOCHGRID_PROFILE=production
export SERVER=tls://nats.example.org:4222
export EPOCHGRID_NATS_URL="$SERVER"
```

For a private CA, export `EPOCHGRID_TLS_CA_PATH` pointing to the readable
PEM bundle in that account. This replaces system roots. Confirm TLS-first
with the operator before setting `EPOCHGRID_TLS_FIRST=true`. For containers
check the environment and paths **inside** the role configuration.

| Session | Set before continuing | Stop if |
| --- | --- | --- |
| Authority | `AUTH_HOME` and the verified service binary path on `PATH` | The home is already initialized or belongs to a different account |
| Control | `CONTROL_HOME` and the verified service binary path on `PATH` | The account shares the authority's state or session bus |
| Alice and Bob separately | `CLIENT_HOME` and the verified client binary path on `PATH` | The home contains another identity or the original keyring is unavailable |

Use `command -v epochgrid-service` or `command -v epochgrid` as appropriate.
If the path differs from the verified installation, fix `PATH` before
starting a role. For an existing deployment use the [restart procedure](routine-restart.md).

Before changing state, compare `id -u` under the two backend accounts.
Require different nonzero values. In each session check the default collection
without reading a credential or prompting for an unlock.

```sh
gdbus call --session --dest org.freedesktop.secrets --object-path /org/freedesktop/secrets/aliases/default --method org.freedesktop.DBus.Properties.Get org.freedesktop.Secret.Collection Locked
```

Require `(<false>,)`. On error or a locked collection, start or unlock the
account's own Secret Service and retry. Check private CA readability in each
session with `test -r "$EPOCHGRID_TLS_CA_PATH"` when configured. For containers
perform the session check on the host as the corresponding UID and verify the
mounts. Do not grant a service account Docker access.

Before enrollment, confirm each owner can unlock the same collection again.
Keep a private unlock method available throughout the trial. If a provider
starts slowly, wait for the original collection and repeat the check. An
unlock command returning zero alone is insufficient. If the bus disappears,
pause maintenance, restore the account's original collection and check the
session again. For [Compose](containers.md#runtime-contract-established-by-the-proof)
refresh stale mounts. Compare the saved inventory **before** any relaunch,
then run offline checks, ordered startup and online validation again. Never
reinitialize a home to recover from a missing session.

## 2. Establish the backend

### Initialize under the authority account

Set `REPLICAS` to `1` or `3`. Run **one** of these commands for the chosen
[authorization mode](auth-callout.md#commands-and-configuration).
In configuration mode agree on the application account name with the broker
operator. This example uses `EPOCHGRID`.

```sh
epochgrid-service --home "$AUTH_HOME" auth-init --auth-mode configuration --target-account EPOCHGRID --replicas "$REPLICAS"
```

In operator-JWT mode obtain both complete public account NKeys from the
broker operator. Follow the [Ed25519 example](byo-nats.md#prepare-account-subjects)
before initialization. Never trim an identifier to fit.

```sh
epochgrid-service --home "$AUTH_HOME" auth-init --auth-mode operator-jwt --auth-account "$AUTH_ACCOUNT_PUBLIC_NKEY" --target-account "$APP_ACCOUNT_PUBLIC_NKEY" --replicas "$REPLICAS"
```

For FR-02 on a disposable deployment, repeat the same command once before
provisioning. Expect refusal and unchanged `auth.json`, `credentials.json` and
`auth.sqlite` (compare local `sha256sum` output privately). If the **first**
attempt found an existing installation, stop and inspect it. Never reset it.

Give the broker operator only the public `deployment-artifacts/` directory.
The operator applies the [account and JetStream resources](byo-nats.md)
and checks [server and account limits](byo-nats.md#check-jetstream-before-provisioning)
before creating streams. Verify [capacity](capacity.md) and replica count. In operator-JWT mode
expect `INCOMPLETE` and a failing offline check until the operator completes
[signing](byo-nats.md#operator-jwt-mode). The authority installs the returned
non-bearer service JWT in `auth.json.operator_jwt.connection_jwt`. Keep signing
seeds with the operator. Never start with a placeholder.

### Bind the stopped roles

Follow the [socket ownership rules](../backend-role-contract.md#local-protocol-and-admission).
Set `IPC_SOCKET` to an absolute socket path outside both homes in a directory
owned by the authority and traversable by control. As control run

```sh
epochgrid-service --home "$CONTROL_HOME" worker-init
```

Convey the printed public NKey and control UID independently to the authority.
Set `WORKER_PUBLIC_NKEY` and `CONTROL_UID` to those values. Set `BINDINGS`
to a new file in a private directory. As authority run

```sh
epochgrid-service --home "$AUTH_HOME" role-bind --worker-uid "$CONTROL_UID" --worker-nkey "$WORKER_PUBLIC_NKEY" --socket "$IPC_SOCKET" > "$BINDINGS"
```

After success transfer only that public file to control. Set `BINDINGS` to
the received file in the control account and run

```sh
epochgrid-service --home "$CONTROL_HOME" worker-configure --bindings "$BINDINGS"
```

### Check both accounts while stopped

Authority account

```sh
epochgrid-service --home "$AUTH_HOME" --server "$SERVER" validate --auth-config "$AUTH_HOME/auth.json" --offline
```

Control account

```sh
epochgrid-service --home "$CONTROL_HOME" --server "$SERVER" validate-control --offline
```

Require both checks to exit zero. Authority `coverage.network` and
`coverage.operator` remain `not_checked` offline. Resolve any failure using
[validation](validation.md) before continuing.

### Start the authority first

Run the service in the foreground or under its supervisor. Keep that session
open. A shell background job can exit when the launching terminal closes.
Use one persistent terminal per role plus a second terminal in each role's
session for checks. If a process exits, inspect its supervisor and run the
saved inventory comparison before restarting.

```sh
epochgrid-service --home "$AUTH_HOME" --server "$SERVER" serve-authority --auth-config "$AUTH_HOME/auth.json"
```

```sh
epochgrid-service --home "$AUTH_HOME" status --role authority --format json
```

Before control starts, exit 1 is expected while waiting for the worker.
Wait for `observations.reconciled` to become true and record this observation
before starting control. Allow time for broker election and replica catch-up.
If your startup deadline expires, inspect broker and role diagnostics. Stop and investigate any
other failure using [diagnostics](diagnostics.md).

### Start control and verify both roles

In the control session start the worker. Keep it running.

```sh
epochgrid-service --home "$CONTROL_HOME" --server "$SERVER" serve-control
```

In a second control terminal, check readiness and the live connection.

```sh
epochgrid-service --home "$CONTROL_HOME" status --role control --format json
epochgrid-service --home "$CONTROL_HOME" --server "$SERVER" validate-control --online --format json
```

Back in the authority session, repeat status and check the deployment.

```sh
epochgrid-service --home "$AUTH_HOME" status --role authority --format json
epochgrid-service --home "$AUTH_HOME" --server "$SERVER" validate --auth-config "$AUTH_HOME/auth.json" --online --format json
```

For R3, supply the other two URLs with repeated `--endpoint` flags on the
authority validation command. See [online inspection](validation.md#online-inspection).
Require ready status and successful online checks for both roles before
issuing invitations. Keep the same accounts, homes and keyring sessions
across [routine restarts](routine-restart.md).

## 3. Enroll and verify two clients

The authority issues two distinct, short-lived invitations using
[user-invite](auth-callout.md#commands-and-configuration) with separate handles
`alice` and `bob`. Deliver each token privately to the intended user. Do not
paste tokens into a command, share a token between users or retain it in logs.

As authority, set `ALICE_TOKEN` and `BOB_TOKEN` to different new files in a
private directory. Use a shell with tracing disabled. Transfer a file only
after its command succeeds. For the FR-04 replacement trial add `--ttl 1`
to Bob's first command, let that token expire unused, then set `BOB_TOKEN`
to a new path and repeat without the override. Deliver only the replacement.

```sh
umask 077
set -C
epochgrid-service --home "$AUTH_HOME" user-invite --handle alice > "$ALICE_TOKEN"
epochgrid-service --home "$AUTH_HOME" user-invite --handle bob > "$BOB_TOKEN"
```

For Compose the host administrator uses `egcompose exec -T authority epochgrid-service
--home /state user-invite --handle alice > "$ALICE_TOKEN"`
and likewise for Bob. Keep redirection on the host.

Each user sets `CLIENT_HOME` to their own fresh home and `TOKEN_FILE` to
their own protected token file. Use the device name `laptop` in this exercise.

```sh
epochgrid --home "$CLIENT_HOME" --server "$SERVER" identity enroll --device laptop < "$TOKEN_FILE"
epochgrid --home "$CLIENT_HOME" device fingerprint
```

Record the printed canonical user IDs. After the binding trial below, dispose
of token files according to local secret-handling policy. Independently compare
all 64 hexadecimal digits of each device fingerprint. Set `PEER_USER` to the other user's canonical ID
and `PEER_FINGERPRINT` to the fingerprint received over that independent channel.
Each user runs the following command before exchanging messages.

```sh
epochgrid --home "$CLIENT_HOME" --server "$SERVER" identity verify "$PEER_USER" --device laptop --fingerprint "$PEER_FINGERPRINT"
```

Stop on a mismatch. Do not approve a value by copying it from the same directory
lookup. If an invitation expires, obtain a new token from the authority for the
same handle, using a new token file. Preserve the existing home and keyring.
Confirm Alice still connects after Bob uses the replacement. For the binding
trial use a disposable second home and session under Alice's control with
the consumed invitation before disposal. Require refusal for the different
key and verify the original device still connects. A same-key retry can succeed.

## 4. Exchange and recover messages

Alice creates a channel and invites Bob.

```sh
epochgrid --home "$CLIENT_HOME" --server "$SERVER" channel create engineering
epochgrid --home "$CLIENT_HOME" --server "$SERVER" channel invite engineering "$PEER_USER" --device laptop
```

Bob joins using Alice's canonical ID.

```sh
epochgrid --home "$CLIENT_HOME" --server "$SERVER" channel join --from "$PEER_USER" --device laptop
```

Both users start the TUI.

```sh
epochgrid --home "$CLIENT_HOME" --server "$SERVER" tui
```

Use `/help` for commands, Tab to cycle to `engineering` and `/status` to
inspect the session. Exchange a unique test message each way. Use Up/Down
to scroll, Page Up for older history and Page Down to return to the latest
messages. Check beyond the visible screen before reporting a missing message. Close Bob's
client and send one more message from Alice. Wait until it appears in the
transcript and the draft field clears. Keep Alice online while reopening
Bob's client. Check that Bob has one copy of each accepted message. A preserved draft requires
explicit retry after reconnect. Check history before resubmitting. Close the
TUI before using CLI commands on the same home.

### Separate recovery trials

- For FR-05 interrupt the sending client's connection during synchronization
  before submission. Require a visible send failure with the unsent text still
  present. An encrypted queued send is a different outcome. If the failure
  cannot be observed, record a blocked trial. Restore connectivity before
  retrying and confirm exactly one accepted copy on both clients.
- For FR-06 close Bob's TUI. Lock only his disposable collection with the OS
  keyring manager. Run the fingerprint command and require a failure with
  unlock guidance. Unlock the original collection in the same session.
  Repeat the terminal's collection check and require `(<false>,)` before
  retrying. If the fingerprint remains unavailable, check the provider and
  session with the administrator. Preserve the original home and keyring.
- Separately, with the keyring unlocked, run the peer verification command
  using a readable, unrelated test CA for this invocation only. For containers
  change the CA bind source for that one client process. Require connection
  failure. Restore the operator CA, verify hostname and clock, and repeat
  successfully. Never disable TLS.

After **each** correction reopen the same home and confirm the original
fingerprint and exactly one copy of each accepted message. Dynamic attachments
are disabled. Live typing is outside the acceptance scope.

## 5. Rehearse administrative recovery

Use only a disposable client. Stop its TUI. Read the
[backup ownership and recovery limits](backup.md) before proceeding.
Set `PACKAGE` and `SECRET_FILE` to new file paths in separate private
locations. Record the original `user_id`, `device_id` and fingerprint
privately. The following filter prints only the two identifiers. Use Python 3
on the host for this filter, including when piping output from a container.

```sh
umask 077
epochgrid --home "$CLIENT_HOME" identity show | python3 -c 'import json,sys; d=json.load(sys.stdin); print(d["user_id"], d["device_id"])'
epochgrid --home "$CLIENT_HOME" recovery export --output "$PACKAGE" --secret-file "$SECRET_FILE"
```

On the recovery host, unlock a fresh Secret Service collection. Set
`RESTORE_HOME` to a new private location and update the two file paths
for this host. Keep this rehearsal offline and leave the source home intact.

```sh
epochgrid --home "$RESTORE_HOME" recovery restore --input "$PACKAGE" --secret-file "$SECRET_FILE"
epochgrid --home "$RESTORE_HOME" recovery status
epochgrid --home "$RESTORE_HOME" identity show | python3 -c 'import json,sys; d=json.load(sys.stdin); print(d["user_id"], d["device_id"])'
```

Compare the two `identity show` results exactly. Use `recovery status` to
check that messaging is disabled and all 64 fingerprint digits match. Stop on any difference. Record only
the comparison result. Account for the extra credential in the rehearsal
keyring when retiring the disposable environment.

## 6. Record the outcome

Keep the [review worksheet](../milestone-37-plan.md#review-worksheet) on the verifier.
Use [FR-01 through FR-06](../milestone-37-plan.md) and the
[operator exercises](../milestone-38-plan.md). Record the exact release and
documentation revisions, digests, operating system, install format, broker
mode, topology, role, elapsed time, check IDs, failures and recovery outcome.
Do not include tokens, session addresses, private keys, message bodies or raw
screen captures. A failed procedure stays in the evidence after correction.
