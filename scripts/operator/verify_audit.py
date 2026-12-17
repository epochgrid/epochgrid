#!/usr/bin/env python3
"""Check ordered v1 audit pages against pre-export audit info, without printing events."""
import argparse
import hashlib
import json
from pathlib import Path
import re


class Invalid(ValueError):
    pass


def require(condition, message):
    if not condition:
        raise Invalid(message)


def unique(pairs):
    obj = dict(pairs)
    require(len(obj) == len(pairs), 'duplicate JSON field')
    return obj


def invalid_constant(_):
    raise Invalid('non-finite number')


def decode(raw):
    obj = json.loads(raw.decode('utf-8'), object_pairs_hook=unique,
                     parse_constant=invalid_constant)
    require(isinstance(obj, dict), 'expected a JSON object')
    return obj


def number(obj, key):
    value = obj.get(key)
    require(type(value) is int and 0 <= value < 2**64, 'invalid integer field')
    return value


def page(path, store, first, after, upper):
    require(not path.name.endswith('.partial') and not path.is_symlink() and path.is_file(),
            'expected a completed regular file')
    digest = hashlib.sha256()
    cursor = after
    with path.open('rb') as stream:
        for index in range(10002):
            line = stream.readline(2050)
            require(line.endswith(b'\n') and len(line) <= 2049, 'missing or oversized export line')
            digest.update(line)
            row = decode(line)
            require(number(row, 'version') == 1 and row.get('store_id') == store,
                    'wrong version or store')
            if index and 'kind' not in row:
                require(number(row, 'sequence') == cursor + 1 <= upper and
                        isinstance(row.get('event'), dict) and
                        all(isinstance(row['event'].get(key), str) and row['event'][key]
                            for key in ('kind', 'stage', 'outcome', 'reason', 'actor')),
                        'unexpected event or sequence')
                cursor += 1
                continue
            require(row.get('kind') == ('completion' if index else 'manifest')
                    and row.get('complete') is bool(index)
                    and row.get('known_coverage_gaps') is True
                    and number(row, 'requested_after') == after
                    and number(row, 'retained_from') == first
                    and number(row, 'upper_sequence') == upper
                    and number(row, 'count') == cursor - after
                    and number(row, 'continuation_cursor') == cursor,
                    'manifest or completion mismatch, including v1 coverage warning')
            if index:
                require(not stream.read(1), 'data after completion')
                require(cursor > after or cursor == upper, 'empty intermediate page')
                return cursor, digest.hexdigest()
    raise Invalid('page exceeds export limit')


def verify(info, paths):
    require(number(info, 'schema') == 1 and info.get('known_coverage_gaps') is True
            and info.get('degraded') is False and number(info, 'unresolved_effects') == 0,
            'inspect audit schema, gaps, unresolved effects and storage health')
    store = info.get('store_id')
    require(isinstance(store, str) and re.fullmatch('[a-f0-9]{32}', store), 'invalid store')
    first = number(info, 'retained_from')
    upper = number(info, 'upper_sequence')
    require(0 < first <= upper + 1 and upper - first + 1 == number(info, 'events'),
            'inconsistent retained range')
    cursor = first - 1
    hashes = []
    for path in paths:
        require(not hashes or cursor < upper, 'extra page')
        cursor, digest = page(path, store, first, cursor, upper)
        hashes.append(digest)
    require(hashes and cursor == upper, 'incomplete snapshot')
    return dict(known_coverage_gaps=True, records=upper - first + 1, page_sha256=hashes)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--info', type=Path, required=True)
    parser.add_argument('pages', nargs='+', type=Path)
    args = parser.parse_args()
    try:
        with args.info.open('rb') as stream:
            raw = stream.read(65537)
        require(len(raw) <= 65536, 'oversized audit info')
        print(json.dumps(verify(decode(raw), args.pages)))
    except Invalid as error:
        parser.error(str(error))
    except (OSError, ValueError, RecursionError):
        parser.error('unreadable or malformed audit input')


if __name__ == '__main__':
    main()
