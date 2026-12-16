# First run with an operator-managed broker

Use this walkthrough for a **disposable qualification deployment**. It has
not yet passed independent first-run review. A public GHCR candidate tag is
insufficient to start a trusted installation. The signed
[engineering.2 prerelease](https://github.com/epochgrid/epochgrid/releases/tag/v0.1.0-engineering.2)
is available for evaluation. It predates the current development fixes.
Obtain the expected revision and artifact digests independently.

## 1. Prepare the installation

Have a verifier follow [consumer verification](releases.md#verify-as-a-consumer)
with a separately trusted copy of the release tools. Transfer only verified bytes and
their expected digests to the target hosts. The application hosts need no
compiler or source checkout.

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

## 2. Establish the backend

1. **Authority** follows [initialization for the selected mode](auth-callout.md#commands-and-configuration)
   exactly once. Keep private state in `AUTH_HOME`. Share only the designated
   public broker artifacts. If initialization finds an existing home, stop
   and inspect it before proceeding. Never reset it to recover from an error.
2. **Broker operator** applies the account, authorization, TLS, stream and
   [capacity contracts](capacity.md). Confirm the requested replica count.
   Return the signed service JWT in operator mode. Do not exchange signing seeds.
3. **Control and authority** complete [role binding](../backend-role-contract.md#setup-under-separate-linux-accounts)
   while stopped. Keep the worker home in `CONTROL_HOME`. Check the public
   worker key and Linux UID before transferring the binding.
4. **Each role** completes its own offline check. Resolve any failed checks
   using [validation](validation.md) before starting either service.

### Check both accounts while stopped

Authority account

```sh
epochgrid-service --home "$AUTH_HOME" --server "$SERVER" validate --auth-config "$AUTH_HOME/auth.json" --offline
```

Control account

```sh
epochgrid-service --home "$CONTROL_HOME" --server "$SERVER" validate-control --offline
```

### Start the authority first

Run the service in the foreground or under its supervisor. Keep that session
open. Run status in a second terminal in the same authority session.

```sh
epochgrid-service --home "$AUTH_HOME" --server "$SERVER" serve-authority --auth-config "$AUTH_HOME/auth.json"
```

```sh
epochgrid-service --home "$AUTH_HOME" status --role authority --format json
```

Before control starts, exit 1 is expected while waiting for the worker.
Check that `observations.reconciled` is true. Stop and investigate any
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

Each user sets `CLIENT_HOME` to their own fresh home and `TOKEN_FILE` to
their own protected token file. Use the device name `laptop` in this exercise.

```sh
epochgrid --home "$CLIENT_HOME" --server "$SERVER" identity enroll --device laptop < "$TOKEN_FILE"
epochgrid --home "$CLIENT_HOME" device fingerprint
```

Record the printed canonical user IDs. Dispose of token files according to
local secret-handling policy. Independently compare all 64 hexadecimal digits
of each device fingerprint. Set `PEER_USER` to the other user's canonical ID
and `PEER_FINGERPRINT` to the fingerprint received over that independent channel.
Each user runs the following command before exchanging messages.

```sh
epochgrid --home "$CLIENT_HOME" --server "$SERVER" identity verify "$PEER_USER" --device laptop --fingerprint "$PEER_FINGERPRINT"
```

Stop on a mismatch. Do not approve a value by copying it from the same directory
lookup. If an invitation expires, obtain a new token from the authority for the
same handle. Preserve the existing home and keyring.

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

Select engineering and exchange a unique test message each way. Close Bob's
client, send one more message from Alice, then reopen Bob's client. Check
that Bob has one copy of each accepted message. A preserved draft requires
explicit retry after reconnect. Check history before resubmitting. Close the
TUI before using CLI commands on the same home.

If the keyring is locked, unlock the original collection in the original
session. If TLS fails, verify hostname, trust roots and clock with the broker
operator. Never disable verification. Reopen the same home and confirm the
identity fingerprint and message history are intact. Dynamic attachments
are disabled. Live typing is outside the acceptance scope.

## 5. Rehearse administrative recovery

Use only a disposable client. Stop its TUI. Read the
[backup ownership and recovery limits](backup.md) before proceeding.
Set `PACKAGE` and `SECRET_FILE` to new file paths in separate private
locations. Record the original device fingerprint from step 3 privately.

```sh
umask 077
epochgrid --home "$CLIENT_HOME" recovery export --output "$PACKAGE" --secret-file "$SECRET_FILE"
```

On the recovery host, unlock a fresh Secret Service collection. Set
`RESTORE_HOME` to a new private location and update the two file paths
for this host. Keep this rehearsal offline and leave the source home intact.

```sh
epochgrid --home "$RESTORE_HOME" recovery restore --input "$PACKAGE" --secret-file "$SECRET_FILE"
epochgrid --home "$RESTORE_HOME" recovery status
```

Check that the user and device match, status reports messaging disabled
and all 64 fingerprint digits match. Stop on any difference. Record only
the comparison result. Account for the extra credential in the rehearsal
keyring when retiring the disposable environment.

## 6. Record the outcome

Use [FR-01 through FR-06](../milestone-37-plan.md) and the
[operator exercises](../milestone-38-plan.md). Record the exact release and
documentation revisions, digests, operating system, install format, broker
mode, topology, role, elapsed time, check IDs, failures and recovery outcome.
Do not include tokens, session addresses, private keys, message bodies or raw
screen captures. A failed procedure stays in the evidence after correction.
