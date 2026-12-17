#!/usr/bin/env python3
"""Prepare or check a review worksheet after independent release verification."""
import argparse
import json
from pathlib import Path

from release import SHA, fields, matches, prerelease, read_json, require
from transition import review

# Each observation belongs to one deployment. Never copy successes between runs.
STEPS = {
    'FR-01.install': 'verifier',
    'FR-01.sessions': 'administrator',
    'FR-02.initialize': 'authority',
    'FR-02.provision': 'broker',
    'FR-02.bind': 'control',
    'FR-03.offline': 'authority',
    'FR-03.worker-offline': 'control',
    'FR-03.handshake': 'control',
    'FR-03.online': 'authority',
    'FR-03.worker-online': 'control',
    'FR-04.invitations': 'authority',
    'FR-04.enroll': 'clients',
    'FR-04.verify': 'clients',
    'FR-04.join': 'clients',
    'FR-05.exchange': 'clients',
    'FR-05.restart': 'clients',
    'FR-05.draft': 'clients',
    'FR-06.keyring': 'clients',
    'FR-06.trust': 'clients',
}


class ObservationError(ValueError):
    """Safe to display because the message uses only known deployment and step names."""


def worksheet(release, docs):
    require(matches(SHA, docs), 'Expected the full documentation commit')
    archive, = [a['sha256'] for a in release['assets'] if a['role'] == 'archive']
    bundle = 'sha256:' + archive
    image = release['image']['registry_digest']
    for digest in (bundle, image):
        review(release, digest, digest, [digest, digest], None)
    return dict(schema=1, revision=release['identity']['commit'], documentation=docs,
                tag=prerelease(release['identity']['version']), platform='Ubuntu 24.04 x86-64',
                bundle=bundle, image=image, deployments={
                    f'{kind}/{mode}/R{replicas}': {
                        step: dict(role=role, attempts=[]) for step, role in STEPS.items()
                    }
                    for kind in ('bundle', 'image')
                    for mode in ('configuration', 'operator-jwt')
                    for replicas in (1, 3)
                })


def check(expected, report):
    fields(report, ' '.join(expected))
    for key in expected:
        if key != 'deployments':
            require(type(report[key]) is type(expected[key]) and report[key] == expected[key],
                    f'Unexpected {key}')
    deployments = report['deployments']
    fields(deployments, ' '.join(expected['deployments']))
    failures = 0
    for name in expected['deployments']:
        results = deployments[name]
        fields(results, ' '.join(STEPS))
        for step in STEPS:
            entry = results[step]
            fields(entry, 'role attempts')
            attempts = entry['attempts']
            if entry['role'] != STEPS[step] or not isinstance(attempts, list) or not attempts:
                raise ObservationError(f'{name} {step} needs a role and observations')
            for attempt in attempts:
                fields(attempt, 'seconds result')
                if (type(attempt['seconds']) is not int or attempt['seconds'] <= 0 or
                        attempt['result'] not in ('pass', 'fail', 'blocked')):
                    raise ObservationError(f'{name} {step} has an invalid observation')
                failures += attempt['result'] != 'pass'
            if attempts[-1]['result'] != 'pass':
                raise ObservationError(f'{name} {step} remains unresolved')
    return failures


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--release', required=True, type=Path, help='verified RELEASE.json')
    parser.add_argument('--docs', required=True, help='full walkthrough commit')
    parser.add_argument('--check', type=Path, help='check a completed worksheet instead of printing a blank one')
    args = parser.parse_args()
    try:
        expected = worksheet(read_json(args.release), args.docs)
        if args.check is None:
            print(json.dumps(expected, indent=2))
        else:
            failures = check(expected, read_json(args.check))
            print(f'Worksheet complete with {failures} earlier failed or blocked observations. Independent review required.')
    except ObservationError as error:
        parser.error(str(error))
    except (OSError, KeyError, TypeError, ValueError, RecursionError):
        parser.error('Invalid worksheet or release metadata. Check identities, fields and deployment coverage.')


if __name__ == '__main__':
    main()
