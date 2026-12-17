#!/usr/bin/env python3
"""Read-only deployment comparison after consumer verification, before opening homes."""
import argparse
import json
from pathlib import Path

from release import HEX, SHA, REPOSITORY, matches, read_json, require


def review(manifest, authority, control, clients, previous):
    identity = manifest['identity']
    require(manifest['schema'] == 1 and identity['repository'] == REPOSITORY
            and matches(SHA, identity['commit']), 'Unsupported release identity')
    archives = [a['sha256'] for a in manifest['assets'] if a['role'] == 'archive']
    image = manifest['image']['registry_digest']
    require(len(archives) == 1 and matches(HEX, archives[0]) and matches('sha256:' + HEX, image),
            'Missing or ambiguous distribution identities')
    allowed = {'sha256:' + archives[0], image}
    require(clients and all(d in allowed for d in (authority, control, *clients)),
            'Role digest outside the selected release. Stop before opening any home.')
    record = dict(schema=1, commit=identity['commit'], authority=authority,
                  control=control, clients=clients)
    if previous is not None:
        require(previous == record,
                'Deployment changed. No in-place upgrade or rollback is approved. Preserve all homes.')
    return record


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--release', type=Path, required=True, help='previously verified RELEASE.json')
    parser.add_argument('--authority', required=True)
    parser.add_argument('--control', required=True)
    parser.add_argument('--client', action='append', required=True, help='repeat in stable deployment order')
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--fresh', action='store_true', help='only for new, empty homes')
    mode.add_argument('--previous', type=Path, help='saved deployment record for the existing homes')
    args = parser.parse_args()
    try:
        previous = None if args.fresh else read_json(args.previous)
        require(args.fresh or isinstance(previous, dict), 'Missing restart record')
        result = review(read_json(args.release), args.authority, args.control, args.client, previous)
    except (OSError, KeyError, TypeError, ValueError) as error:
        parser.error(str(error))
    print(json.dumps(result, sort_keys=True))


if __name__ == '__main__':
    main()
