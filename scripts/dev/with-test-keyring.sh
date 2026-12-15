#!/usr/bin/env bash
# Never connect tests to the caller's session/keyring. Secret bytes stay in the
# encrypted disposable GNOME keyring; its random password is piped, never logged.
set -euo pipefail
if [[ "${1:-}" == --session ]]; then
  shift
  # Supervise the original Secret Service owner. A replacement activated by
  # D-Bus can have a locked collection even when the readiness check passed.
  operation=startup
  export GNOME_KEYRING_CONTROL="$XDG_RUNTIME_DIR/keyring"
  mkdir -m 700 -p "$GNOME_KEYRING_CONTROL"
  keyring_owner_matches() {
    local owner
    owner=$(LC_ALL=C timeout 3 gdbus call --session --dest org.freedesktop.DBus \
      --object-path /org/freedesktop/DBus --method org.freedesktop.DBus.GetConnectionUnixProcessID \
      org.freedesktop.secrets 2>/dev/null) || return 1
    [[ "$owner" == "(uint32 $daemon_pid,)" ]]
  }
  finish_test_keyring() {
    local status=$? daemon_status=0 lost=0
    trap - EXIT
    if ! keyring_owner_matches; then lost=1; fi
    if ! kill -TERM "$daemon_pid" 2>/dev/null; then lost=1; fi
    wait "$daemon_pid" 2>/dev/null || daemon_status=$?
    if (( lost )); then
      echo "EpochGrid keyring: operation=$operation owner_lost=1 daemon_exit=$daemon_status" >&2
      if (( status == 0 )); then status=1; fi
    fi
    if (( status != 0 )); then echo "EpochGrid keyring: operation=$operation exit=$status" >&2; fi
    exit "$status"
  }
  ulimit -c 0
  head -c 32 /dev/urandom | base64 | gnome-keyring-daemon --foreground --unlock \
    --components=secrets --control-directory="$GNOME_KEYRING_CONTROL" >/dev/null 2>&1 &
  daemon_pid=$!
  trap finish_test_keyring EXIT
  timeout 10 gdbus wait --session org.freedesktop.secrets
  keyring_owner_matches
  # Verify readiness with a bounded operation before starting the test command.
  operation=readiness
  timeout 10 bash -c 'printf ready | secret-tool store --label=EpochGrid-test application epochgrid-test-ready'
  timeout 10 secret-tool clear application epochgrid-test-ready
  operation=test-command
  "$@"
  exit $?
fi
for tool in dbus-run-session gdbus gnome-keyring-daemon secret-tool timeout; do
  command -v "$tool" >/dev/null || { echo "Missing $tool; install dbus-daemon libglib2.0-bin gnome-keyring libsecret-tools" >&2; exit 2; }
done
umask 077
keyring_root=$(mktemp -d /tmp/epochgrid-keyring.XXXXXX)
trap 'rm -rf "$keyring_root"' EXIT
export XDG_DATA_HOME="$keyring_root/data" XDG_CONFIG_HOME="$keyring_root/config" XDG_RUNTIME_DIR="$keyring_root/runtime"
mkdir -m 700 -p "$XDG_DATA_HOME" "$XDG_CONFIG_HOME" "$XDG_RUNTIME_DIR"
unset DBUS_SESSION_BUS_ADDRESS GNOME_KEYRING_CONTROL SSH_AUTH_SOCK
dbus-run-session -- bash "$0" --session "$@"
