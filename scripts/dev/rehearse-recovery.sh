#!/usr/bin/env bash
# Exercise only disposable identities. Destroy the source keyring before restore.
set -euo pipefail
cd "$(dirname "$0")/../.."
umask 077
root=$(mktemp -d /tmp/epochgrid-recovery.XXXXXX)
trap 'rm -rf "$root"' EXIT
export EPOCHGRID_PROFILE=production EPOCHGRID_NATS_URL=tls://unused.invalid:4222
unset EPOCHGRID_HOME EPOCHGRID_TLS_CA_PATH EPOCHGRID_TLS_MIN_VERSION EPOCHGRID_TLS_FIRST
client=${1:-target/debug/epochgrid}
restore_client=${2:-"$client"}
keyring=scripts/dev/with-test-keyring.sh
mkdir "$root/packages" "$root/secrets"
package="$root/packages/client.egrecovery"
secret="$root/secrets/client.egsecret"

source_report=$("$keyring" bash -ec '
  "$1" --home "$2" identity init alice --device laptop >/dev/null
  "$1" --home "$2" identity show > "$2.identity"
  "$1" --home "$2" device fingerprint
  "$1" --home "$2" recovery export --output "$3" --secret-file "$4" >/dev/null
' export "$client" "$root/original home" "$package" "$secret")
fingerprint=$(sed -n 's/^Fingerprint: //p' <<<"$source_report")
[[ $fingerprint =~ ^[[:xdigit:]]{4}(" "[[:xdigit:]]{4}){15}$ ]] || {
  echo 'Missing original device fingerprint' >&2
  exit 1
}

restored=$("$keyring" bash -ec '
  "$1" --home "$2" recovery restore --input "$3" --secret-file "$4"
  "$1" --home "$2" identity show > "$2.identity"
  "$1" --home "$2" recovery status
' restore "$restore_client" "$root/restored home" "$package" "$secret")
python3 - "$root/original home.identity" "$root/restored home.identity" <<'PYTHON'
import json
from pathlib import Path
import sys

def identity(path):
    payload = json.loads(Path(path).read_text())
    return payload['user_id'], payload['device_id']

if identity(sys.argv[1]) != identity(sys.argv[2]):
    raise SystemExit('Restored user or device differs')
PYTHON
for expected in 'EpochGrid recovery-only identity restored: alice/laptop' \
    'EpochGrid recovery-only home: identity administration; messaging disabled' \
    "Device fingerprint: $fingerprint"; do
  grep -Fxq "$expected" <<<"$restored" || {
    echo 'Restored identity, fingerprint or recovery mode did not match' >&2
    exit 1
  }
done
echo 'Recovery rehearsal passed with a fresh keyring and matching administrative identity'
