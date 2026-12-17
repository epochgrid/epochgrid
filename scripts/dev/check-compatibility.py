#!/usr/bin/env python3
"""Check fixed M36 references, or compare a selected binary in an isolated test session."""
import argparse
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import re
import select
import subprocess
import tempfile

from binaries import binary

ROOT = Path(__file__).resolve().parents[2]
CORPUS = ROOT / 'scripts/ci/compatibility'


def verify_inventory():
    manifest = json.loads(CORPUS.with_suffix('.json').read_text())
    expected = {
        'crates/epochgrid-core/src/signed-v1.json',
        'crates/epochgrid-core/src/application-v1.json',
        'crates/epochgrid-core/src/validation/online-v1.json',
        'crates/epochgrid-service/src/status-v1.json',
        'crates/epochgrid-core/src/wire/v1-reference.json',
        'crates/epochgrid-service/src/roles/ipc-v1.json',
        'crates/epochgrid-core/src/deployment/engineering-2-capacity.json',
        'scripts/ci/compatibility/delegation-engineering-2.json',
        *(f'scripts/ci/compatibility/{kind}-engineering-2-r{r}.json'
          for kind in ('deployment', 'validation', 'pending') for r in (1, 3)),
    }
    if manifest['version'] != 1:
        raise ValueError('unknown compatibility inventory')
    for item in manifest['fixtures']:
        path = item['path']
        if path not in expected:
            raise ValueError(f'unexpected or repeated fixture: {path}')
        expected.remove(path)
        if not (re.fullmatch('[0-9a-f]{40}', item['source']) and item['format'] and item['expected']):
            raise ValueError(f'incomplete fixture provenance: {path}')
        if hashlib.sha256((ROOT / path).read_bytes()).hexdigest() != item['sha256']:
            raise ValueError(f'fixture changed: {path}')
    if expected:
        raise ValueError(f'missing references: {sorted(expected)}')
    print('Compatibility inventory v1 verified')


def compare(actual, expected, label):
    if json.dumps(actual, sort_keys=True) != json.dumps(expected, sort_keys=True):
        raise ValueError(f'{label} differs from engineering.2')


@contextmanager
def image_bus(fixture):
    # Run D-Bus and the application under the same Docker security profile.
    # Only the helper sees the temporary keyring. The app gets its bus socket.
    if os.getuid() != 1000 or os.getgid() != 1000:
        raise ValueError('the Ubuntu qualification helper requires host UID/GID 1000')
    with tempfile.TemporaryDirectory() as scratch:
        command = [
            'docker', 'run', '--rm', '-i', '--pull=never', '--network=none', '--user=1000:1000',
            '--mount', f'type=bind,src={scratch},dst=/tmp',
            '--mount', f'type=bind,src={ROOT / "scripts/dev/with-test-keyring.sh"},dst=/session,readonly',
            fixture, 'bash', '/session', 'bash', '-ec', 'echo "$DBUS_SESSION_BUS_ADDRESS"; cat >/dev/null',
        ]
        with subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True) as helper:
            try:
                if not select.select([helper.stdout], [], [], 25)[0]:
                    raise TimeoutError('keyring helper startup timed out')
                address = helper.stdout.readline().strip()
                bus = re.fullmatch(r'unix:path=/tmp/(dbus-[A-Za-z0-9]+)(?:,guid=[0-9a-f]+)?', address)
                if not bus or not (Path(scratch) / bus[1]).is_socket():
                    raise ValueError('expected a disposable session bus socket')
                yield Path(scratch) / bus[1]
            finally:
                helper.stdin.close()
                if helper.wait(timeout=15):
                    raise RuntimeError('keyring helper failed')


def image_command(image, home, socket):
    if not re.fullmatch(r'ghcr.io/epochgrid/epochgrid@sha256:[0-9a-f]{64}', image):
        raise ValueError('expected a verified EpochGrid registry digest')
    home.mkdir(mode=0o700)
    return [
        'docker', 'run', '--rm', '--pull=never', '--network=none', '--read-only',
        '--cap-drop=ALL', '--security-opt=no-new-privileges', '--user', f'{os.getuid()}:{os.getgid()}',
        '--mount', f'type=bind,src={home},dst={home}',
        '--mount', f'type=bind,src={socket},dst=/tmp/session-bus,readonly',
        '--env', 'DBUS_SESSION_BUS_ADDRESS=unix:path=/tmp/session-bus', '--env', 'EPOCHGRID_PROFILE',
        '--entrypoint', '/usr/local/bin/epochgrid-service', image,
    ]


def rehearse(replicas, mode, image=None, socket=None):
    env = {k: v for k, v in os.environ.items() if not k.startswith('EPOCHGRID_TLS_')}
    env.pop('EPOCHGRID_NATS_URL', None)
    env['EPOCHGRID_PROFILE'] = 'production'
    with tempfile.TemporaryDirectory() as directory:
        home = Path(directory) / 'authority'
        command = image_command(image, home, socket) if image else [binary('epochgrid-service')]
        command.extend(['--home', str(home)])
        init = [*command, 'auth-init', '--replicas', str(replicas), '--auth-mode', mode]
        pending = mode == 'operator-jwt'
        if pending:
            delegation = json.loads((CORPUS / 'delegation-engineering-2.json').read_bytes())
            init.extend(['--auth-account', delegation['authentication_account'],
                         '--target-account', delegation['application_account']])
        subprocess.run(init,
                       env=env, stdout=subprocess.DEVNULL, check=True, timeout=30)
        public = home / 'deployment-artifacts'
        actual = {p.name: json.loads(p.read_bytes()) for p in public.glob('*.json')}
        expected = json.loads((CORPUS / f'deployment-engineering-2-r{replicas}.json').read_bytes())
        if pending:
            # Bind every per-home public value to its source role. Never log auth.json.
            config = json.loads((home / 'auth.json').read_bytes())
            delegation['application_signing_keys'] = [config['issuer']['public_key']]
            delegation['external_authorization']['xkey'] = config['encryption']['public_key']
            user = config['connection']['public_key']
            delegation['external_authorization']['auth_users'] = [user]
            delegation['service_user']['subject'] = user
            expected['operator-delegation.json'] = delegation
        compare(actual, expected, f'{mode} R{replicas} public deployment files')

        kind = 'pending' if pending else 'validation'
        reference = json.loads((CORPUS / f'{kind}-engineering-2-r{replicas}.json').read_bytes())
        result = subprocess.run([*command, '--server', 'tls://nats.example.org:4222', 'validate',
                                 '--auth-config', str(home / 'auth.json'), '--offline', '--format', 'json'],
                                env=env, capture_output=True, timeout=30)
        if result.returncode != (1 if pending else 0):
            raise ValueError(f'{mode} R{replicas} unexpected validation exit {result.returncode}')
        report = json.loads(result.stdout)
        for data in (reference, report):
            data['checks'].sort(key=lambda check: check['id'])
        compare(report, reference, f'{mode} R{replicas} offline report')
        print(f'{mode} R{replicas} public documents and offline validation match engineering.2')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--live', action='store_true', help='run under with-test-keyring.sh only')
    parser.add_argument('--image', help='locally cached verified GHCR digest for --live')
    parser.add_argument('--fixture', help='cached Ubuntu qualification helper for --image')
    args = parser.parse_args()
    if bool(args.image) != bool(args.fixture) or (args.image and args.live):
        parser.error('use --image and --fixture together, separately from --live')
    if args.image:
        verify_inventory()
        with image_bus(args.fixture) as socket:
            for mode in ('configuration', 'operator-jwt'):
                for count in (1, 3):
                    rehearse(count, mode, args.image, socket)
    elif args.live:
        if not os.environ.get('XDG_RUNTIME_DIR', '').startswith('/tmp/epochgrid-keyring.'):
            parser.error('use scripts/dev/with-test-keyring.sh')
        for mode in ('configuration', 'operator-jwt'):
            for count in (1, 3):
                rehearse(count, mode)
    else:
        verify_inventory()
