"""Audit page continuity and incomplete-export regression checks."""
import hashlib
import json
from pathlib import Path
import tempfile
import unittest

from verify_audit import verify


class ExportTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.info = dict(schema=1, store_id='a' * 32, retained_from=8, upper_sequence=10,
                         events=3, known_coverage_gaps=True, unresolved_effects=0, degraded=False)

    def write(self, after, end):
        base = dict(version=1, store_id=self.info['store_id'])
        header = dict(base, kind='manifest', complete=False, count=0, continuation_cursor=after,
                      requested_after=after, retained_from=8, upper_sequence=10, known_coverage_gaps=True)
        event = dict(kind='export', stage='intent', outcome='unknown', reason='verified', actor='authority')
        records = [dict(base, sequence=i, event=event) for i in range(after+1, end+1)]
        footer = dict(header, kind='completion', complete=True, count=end-after, continuation_cursor=end)
        path = self.root / str(after)
        path.write_text(''.join(json.dumps(row) + '\n' for row in [header, *records, footer]))
        return path

    def test_ordered_pages_after_retention(self):
        pages = [self.write(7, 9), self.write(9, 10)]
        self.assertEqual(verify(self.info, pages), dict(known_coverage_gaps=True, records=3, page_sha256=[
            hashlib.sha256(p.read_bytes()).hexdigest() for p in pages]))
        for invalid in ([], pages[:1], pages[::-1], pages * 2, [pages[0], pages[0]]):
            with self.assertRaises(ValueError):
                verify(self.info, invalid)

    def test_health_and_store(self):
        page = self.write(7, 10)
        for change in (dict(degraded=True), dict(known_coverage_gaps=False),
                       dict(unresolved_effects=1), dict(store_id='b'*32), dict(events=2)):
            with self.assertRaises(ValueError):
                verify(dict(self.info, **change), [page])

    def test_damaged_or_incomplete_page(self):
        page = self.write(7, 10)
        raw = page.read_bytes()
        for damaged in (raw[:-1], raw + b'{}\n', raw.replace(b'"sequence": 8', b'"sequence": 9'),
                        raw.replace(b'"known_coverage_gaps": true', b'"known_coverage_gaps": false'),
                        raw.replace(b'"count": 3', b'"count": 2'), raw.replace(b'"complete": true', b'"complete": 1'),
                        raw.replace(b'"sequence": 8', b'"sequence": 7, "sequence": 8'),
                        raw.replace(b'"continuation_cursor": 10', b'"continuation_cursor": 9'),
                        raw.replace(b'"version": 1', b'"version": true'), b'x'*2050):
            page.write_bytes(damaged)
            with self.assertRaises(ValueError):
                verify(self.info, [page])
        page.write_bytes(raw)
        with self.assertRaises(ValueError):
            verify(self.info, [page.rename(page.with_suffix('.partial'))])


if __name__ == '__main__':
    unittest.main()
