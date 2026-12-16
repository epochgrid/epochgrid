#!/usr/bin/env python3
"""Exercise a previously verified and extracted release on stock Ubuntu, offline."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess

BASE = 'ubuntu:24.04@sha256:fe81560990fae86dc4743202b2cb4d3df98d0bcf949173cecef15ce1127ef852'
INSTALL = r'''
set -eu
. /etc/os-release
test "$VERSION_ID" = 24.04
test "$(uname -m)" = x86_64
echo "$PRETTY_NAME, uid $(id -u)"
export HOME="/tmp/new user"
export PATH="$HOME/.local/bin:/usr/bin:/bin"
mkdir -p "$HOME/.local/bin"
for binary in epochgrid epochgrid-service; do
    install -m 0755 "/verified bundle/$binary" "$HOME/.local/bin/$binary"
    test "$(command -v "$binary")" = "$HOME/.local/bin/$binary"
    actual=$("$binary" --version)
    echo "$actual"
    test "$actual" = "$binary $1"
    "$binary" --help >/dev/null
done
for command in "identity enroll" "identity verify" "device fingerprint" "channel create" \
    "channel invite" "channel join" tui "recovery export" "recovery restore" "recovery status"; do
    epochgrid $command --help >/dev/null
done
for command in validate validate-control serve-authority serve-control status user-invite; do
    epochgrid-service "$command" --help >/dev/null
done
test -z "$(find "$HOME" -mindepth 1 ! -path "$HOME/.local" ! -path "$HOME/.local/bin" \
    ! -path "$HOME/.local/bin/epochgrid" ! -path "$HOME/.local/bin/epochgrid-service" -print)"
echo "First-run help checks passed without creating application state under HOME"
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('bundle', type=Path, help='verified directory containing BUILD.json and bin/')
    parser.add_argument('--commit', required=True, help='independently expected full release revision')
    args = parser.parse_args()
    root = args.bundle.resolve(strict=True)
    build = json.loads((root / 'BUILD.json').read_text())
    if build['commit'] != args.commit or build['local'] or build['dirty']:
        parser.error('expected a clean release bundle at the selected revision')
    for name in ('bin/epochgrid', 'bin/epochgrid-service'):
        with (root / name).open('rb') as binary:
            if hashlib.file_digest(binary, 'sha256').hexdigest() != build['files'][name]['sha256']:
                parser.error(f'{name} differs from the verified inventory')
    subprocess.run([
        'docker', 'run', '--rm', '--pull=never', '--network=none', '--read-only',
        '--user=1000:1000', '--tmpfs=/tmp:exec,size=128m', '--platform=linux/amd64',
        '--mount', f'type=bind,src={root / "bin"},dst=/verified bundle,readonly',
        BASE, '/bin/sh', '-ec', INSTALL, 'install', build['version'],
    ], check=True, timeout=90)


if __name__ == '__main__':
    main()
