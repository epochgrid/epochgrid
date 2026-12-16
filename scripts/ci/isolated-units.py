#!/usr/bin/env python3
"""Give each core test its own D-Bus and Secret Service within the suite watchdog."""
from concurrent.futures import ThreadPoolExecutor
import os
import time
import subprocess
import sys

from runtime import ROOT, listed


def selected_tests(names, ignored, separate):
    if len(set(names)) != len(names) or not set(ignored).issubset(names):
        raise ValueError('Invalid unit discovery')
    active = set(names) - set(ignored)
    if not set(separate).issubset(active) or not active.difference(separate):
        raise ValueError('Missing parser campaign or ordinary unit tests')
    return sorted(active.difference(separate))


def run(path, separate):
    ignored = listed(path, True)
    names = selected_tests(listed(path), ignored, separate)
    workers = int(os.environ.get('EPOCHGRID_TEST_THREADS') or min(8, len(os.sched_getaffinity(0))))
    print(f'Isolated core units: {len(names)} active, {len(ignored)} ignored, '
          f'{len(separate)} separate campaigns, {workers} workers', flush=True)
    for name in ignored:
        print(f'ignored: {name}', flush=True)

    def execute(name):
        start = time.monotonic()
        result = subprocess.run([ROOT / 'scripts/dev/with-test-keyring.sh', path, '--exact', name],
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        if result.returncode or b'test result: ok. 1 passed;' not in result.stdout:
            sys.stdout.buffer.write(result.stdout)
            print(f'FAILED: {name}', flush=True)
            return name
        print(f'ok: {name} seconds={time.monotonic() - start:.3f}', flush=True)
        return None

    with ThreadPoolExecutor(max_workers=workers) as pool:
        failures = [name for name in pool.map(execute, names) if name]
    if failures:
        raise SystemExit(f'Failed isolated units: {failures}')


if __name__ == '__main__':
    run(sys.argv[1], sys.argv[2:])
