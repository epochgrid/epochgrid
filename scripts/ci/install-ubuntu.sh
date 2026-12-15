#!/usr/bin/env bash
# Only Ubuntu packages are required. Do not refresh unrelated runner feeds.
set -euo pipefail
source /etc/os-release
[[ "$ID" == ubuntu && "$VERSION_ID" == 24.04 && $# -gt 0 ]]
sources=/etc/apt/sources.list.d/ubuntu.sources
if [[ ! -s "$sources" ]]; then
  # Older runner images may use a combined legacy sources.list.
  sources=$(mktemp --suffix=.list)
  trap 'rm -f "$sources"' EXIT
  printf '%s\n' \
    'deb [signed-by=/usr/share/keyrings/ubuntu-archive-keyring.gpg] https://archive.ubuntu.com/ubuntu noble main universe' \
    'deb [signed-by=/usr/share/keyrings/ubuntu-archive-keyring.gpg] https://archive.ubuntu.com/ubuntu noble-updates main universe' \
    'deb [signed-by=/usr/share/keyrings/ubuntu-archive-keyring.gpg] https://security.ubuntu.com/ubuntu noble-security main universe' >"$sources"
  chmod 644 "$sources"
fi
options=(-o "Dir::Etc::sourcelist=$sources" -o Dir::Etc::sourceparts=-)
sudo apt-get "${options[@]}" update --error-on=any
sudo apt-get "${options[@]}" install -y --no-install-recommends "$@"
