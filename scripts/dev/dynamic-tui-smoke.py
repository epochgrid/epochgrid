#!/usr/bin/env python3
"""Bounded real-PTY chat over Auth Callout, without static device users."""
from binaries import binary
from contextlib import contextmanager, ExitStack
import importlib.util
import os
import sys
import json
from pathlib import Path
import re
import socket
import select
import socketserver
import threading
import time
import subprocess
import tempfile

spec = importlib.util.spec_from_file_location('tui_smoke', Path(__file__).with_name('tui-smoke.py'))
tui = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tui)
SERVICE = binary('epochgrid-service')


class ClientProxy(socketserver.ThreadingTCPServer):
    """Interrupt only Bob's transport, leaving the Auth Callout service online."""
    daemon_threads = True

    def __init__(self, port):
        self.upstream_port = port
        self.online = threading.Event()
        self.online.set()
        super().__init__(('127.0.0.1', 0), ProxyHandler)
        self.thread = threading.Thread(target=self.serve_forever, daemon=True)
        self.thread.start()

    def close(self):
        self.online.clear()
        self.shutdown()
        self.server_close()
        self.thread.join(timeout=5)


class ProxyHandler(socketserver.BaseRequestHandler):
    def handle(self):
        if not self.server.online.is_set():
            return
        try:
            with socket.create_connection(('127.0.0.1', self.server.upstream_port), timeout=1) as upstream:
                self.request.settimeout(1)
                while self.server.online.is_set():
                    readable, _, _ = select.select([self.request, upstream], [], [], 0.05)
                    for source in readable:
                        data = source.recv(65536)
                        if not data:
                            return
                        destination = upstream if source is self.request else self.request
                        destination.sendall(data)
        except OSError:
            pass  # Connection loss is the fault this fixture injects.


def wait(predicate, label, timeout=25):
    """Retain the stage and final connection state without recording screen contents."""
    start = time.monotonic()
    outcome = 'operation_failure'
    try:
        tui.wait(predicate, label, timeout=timeout)
        outcome = 'passed'
    except (TimeoutError, subprocess.TimeoutExpired):
        outcome = 'dependency_timeout'
        raise
    except tui.WaitTimeout:
        outcome = 'operation_timeout'
        raise TimeoutError(f'dynamic TUI timed out during {label}') from None
    finally:
        states = []
        notices = []
        for index, client in enumerate(tui.CLIENTS):
            if client.process.poll() is not None:
                states.append('closed')
            else:
                screen = client.screen.text
                states.append('offline' if 'Offline' in screen else
                              'online' if 'Online' in screen else 'unknown')
                if outcome != 'passed':
                    for marker in ('draft retained', 'sync before send timed out', 'join timed out',
                                   'invite timed out', 'Sync failed', 'Action failed'):
                        if marker in screen:
                            notices.append(dict(client=index, notice=marker))
        record = dict(operation=label, category=outcome, clients=states, notices=notices,
                      seconds=round(time.monotonic() - start, 3), deadline=timeout)
        print('EpochGrid dynamic TUI: ' + json.dumps(record), flush=True)


@contextmanager
def client_session(user):
    """Keep one supervised disposable bus per client across enrollment and restart."""
    helper = Path(__file__).with_name('with-test-keyring.sh')
    handshake = """
import json, os, sys
keys = ('DBUS_SESSION_BUS_ADDRESS', 'GNOME_KEYRING_CONTROL', 'XDG_RUNTIME_DIR',
        'XDG_CONFIG_HOME', 'XDG_DATA_HOME')
print(json.dumps({key: os.environ[key] for key in keys}), flush=True)
sys.stdin.read()
"""
    with subprocess.Popen([helper, sys.executable, '-c', handshake], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, text=True) as process:
        try:
            if not select.select([process.stdout], [], [], 25)[0]:
                raise TimeoutError(f'{user} keyring startup')
            line = process.stdout.readline()
            if not line:
                raise RuntimeError(f'{user} keyring unavailable')
            yield {**os.environ, **json.loads(line)}
        finally:
            process.stdin.close()
            if process.wait(timeout=15):
                raise RuntimeError(f'{user} keyring supervision failed')


def local_fingerprint(output, user):
    # Read only the device's own CLI output, never a directory lookup.
    if f'EpochGrid device: {user}/laptop' not in output.splitlines():
        raise ValueError('unexpected enrolled identity')
    values = re.findall(r'^Fingerprint: ([0-9a-fA-F ]+)$', output, re.MULTILINE)
    if len(values) != 1 or len(values[0].replace(' ', '')) != 64:
        raise ValueError('expected one complete fingerprint')
    return values[0].replace(' ', '').lower()


def check_history(root, messages, sessions):
    # Both clients are stopped. A late duplicate must still fail this check.
    for user in ('alice', 'bob'):
        counts = [tui.query(root, user, 'SELECT COUNT(*) FROM transcript WHERE plaintext=?',
                            (message.encode(),), env=sessions[user]) for message in messages]
        print('EpochGrid final history: ' + json.dumps(dict(client=user, counts=counts)), flush=True)
        if counts != [1] * len(messages):
            raise AssertionError('expected one copy per message')


def run(disconnect_before_join=False):
    processes = []
    proxy = None
    with tempfile.TemporaryDirectory(prefix='epochgrid-dynamic-tui-') as directory, ExitStack() as stack:
        sessions = {user: stack.enter_context(client_session(user)) for user in ('alice', 'bob')}
        buses = {session['DBUS_SESSION_BUS_ADDRESS'] for session in sessions.values()}
        if len(buses) != 2 or os.environ.get('DBUS_SESSION_BUS_ADDRESS') in buses:
            raise RuntimeError('expected independent client and service keyrings')
        root = Path(directory)
        backend = root / 'backend'
        def service(*args, **kwargs):
            return subprocess.run([SERVICE, '--home', str(backend), *args],
                                  capture_output=True, check=True, timeout=10, **kwargs)
        service('auth-init')
        config_path = backend / 'auth.json'
        config = json.loads(config_path.read_text())
        config.update(development_plaintext=True, authorization_ttl_seconds=6)
        config_path.write_text(json.dumps(config))
        with socket.socket() as sock:
            sock.bind(('127.0.0.1', 0))
            port = sock.getsockname()[1]
        url = f'nats://127.0.0.1:{port}'
        nats_config = (f'listen: 127.0.0.1:{port}\nmax_payload: 65536\n'
                       f'jetstream {{store_dir: "{root / "jetstream"}"}}\n' +
                       (backend / 'nats-reference.conf').read_text())
        (root / 'nats.conf').write_text(nats_config)
        try:
            with (root / 'nats.log').open('wb') as log:
                broker = subprocess.Popen([tui.SERVER, '-c', str(root / 'nats.conf')], stdout=log, stderr=log)
            processes.append(broker)
            def listening():
                try:
                    with socket.create_connection(('127.0.0.1', port), timeout=0.2):
                        return True
                except OSError:
                    return False
            wait(listening, 'NATS listener', timeout=10)
            with (root / 'backend.log').open('wb') as log:
                daemon = subprocess.Popen([SERVICE, '--home', str(backend), '--server', url,
                    'serve', '--auth-config', str(config_path)], stdout=log, stderr=log)
            processes.append(daemon)
            wait(lambda: 'service ready' in (root / 'backend.log').read_text(), 'Auth Callout ready', timeout=10)
            def client(name, *args, token=None):
                return subprocess.run([tui.BINARY, '--home', str(root / name), '--server', url, *args],
                                      input=token, env=sessions[name], capture_output=True,
                                      check=True, timeout=10).stdout.decode()

            users = {}
            for name in ('alice', 'bob'):
                token = service('user-invite', '--handle', name).stdout.strip()
                users[name] = token.decode().split('.')[1]
                result = client(name, 'identity', 'enroll', '--device', 'laptop', token=token)
                if f'EpochGrid device enrolled: {users[name]}/laptop' not in result.splitlines():
                    raise ValueError('missing enrollment confirmation')

            def fingerprints():
                return {name: local_fingerprint(client(name, 'device', 'fingerprint'), user)
                        for name, user in users.items()}

            original = fingerprints()
            if len(set(original.values())) != 2 or len(set(users.values())) != 2:
                raise ValueError('expected two independent identities')
            for name, peer in [('alice', 'bob'), ('bob', 'alice')]:
                client(name, 'identity', 'verify', users[peer], '--device', 'laptop',
                       '--fingerprint', original[peer])
            print('EpochGrid two distinct devices verified each other before chat', flush=True)
            alice = tui.Client(root, 'alice', url, env=sessions['alice'])
            if disconnect_before_join:
                proxy = ClientProxy(port)
            bob_url = f'nats://127.0.0.1:{proxy.server_address[1]}' if proxy else url
            bob = tui.Client(root, 'bob', bob_url, env=sessions['bob'])
            wait(lambda: all('Online' in c.screen.text for c in (alice, bob)), 'dynamic TUI online')
            alice.type('/create engineering\r')
            wait(lambda: tui.query(root, 'alice', 'SELECT COUNT(*) FROM groups', env=sessions['alice']) == 1, 'create channel')
            alice.type(f'/invite {users["bob"]} laptop\r')
            wait(lambda: 'Invitation delivered' in alice.screen.text, 'dynamic invitation')
            if disconnect_before_join:
                proxy.online.clear()
                wait(lambda: 'Offline' in bob.screen.text, 'Bob observes disconnect')
            bob.type(f'/join {users["alice"]} laptop\r')
            if disconnect_before_join:
                wait(lambda: 'Waiting for connection to join channel' in bob.screen.text,
                         'offline join retained')
                proxy.online.set()
            wait(lambda: tui.query(root, 'bob', 'SELECT COUNT(*) FROM groups', env=sessions['bob']) == 1
                     and 'Channel joined' in bob.screen.text
                     and '> #engineering' in bob.screen.text, 'dynamic join')
            if disconnect_before_join:
                bob.close()
                bob = tui.Client(root, 'bob', bob_url, env=sessions['bob'])
                wait(lambda: 'Online' in bob.screen.text and '> #engineering' in bob.screen.text,
                         'joined channel survives restart')
                assert tui.query(root, 'bob', 'SELECT COUNT(*) FROM groups', env=sessions['bob']) == 1
                tui.finish(root, [alice, bob], processes, [])
                print('EpochGrid single offline join, reconnect and joined-channel restart passed')
                return
            secrets = ['DYNAMIC_TUI_ALICE_91F3', 'DYNAMIC_TUI_BOB_28A4', 'DYNAMIC_TUI_OFFLINE_45B1']
            alice.type(secrets[0] + '\r')
            wait(lambda: tui.has(root, 'bob', secrets[0], env=sessions['bob']) and secrets[0] in bob.screen.text, 'Alice to Bob')
            bob.type(secrets[1] + '\r')
            wait(lambda: tui.has(root, 'alice', secrets[1], env=sessions['alice']) and secrets[1] in alice.screen.text, 'Bob to Alice')
            bob.close()
            alice.type(secrets[2] + '\r')
            wait(lambda: tui.query(root, 'alice', 'SELECT COUNT(*) FROM transcript WHERE plaintext=? AND stream_sequence IS NOT NULL', (secrets[2].encode(),), env=sessions['alice']) == 1, 'offline message persisted')
            bob = tui.Client(root, 'bob', url, env=sessions['bob'])
            wait(lambda: all(tui.has(root, 'bob', message, env=sessions['bob']) for message in secrets)
                     and secrets[2] in bob.screen.text, 'restart and offline catch-up')
            assert (root / 'nats.conf').read_text() == nats_config
            tui.finish(root, [alice, bob], processes, secrets)
            if fingerprints() != original:
                raise ValueError('device identity changed after restart')
            check_history(root, secrets, sessions)
            print('EpochGrid dynamic TUI create/invite/join, bidirectional MLS chat, restart/offline history and ciphertext-only storage passed')
        except Exception as error:
            # Logs, subprocess arguments and PTY output may contain private test data.
            print('EpochGrid dynamic TUI failure: ' + type(error).__name__, flush=True)
            raise RuntimeError('dynamic TUI rehearsal failed') from None
        finally:
            if proxy:
                proxy.close()
            for client in tui.CLIENTS:
                client.cleanup()
            for process in processes:
                if process.poll() is None:
                    process.kill()
                process.wait(timeout=5)


if __name__ == '__main__':
    import argparse
    parser = argparse.ArgumentParser()
    parser.add_argument('--disconnect-before-join', action='store_true')
    run(parser.parse_args().disconnect_before_join)
