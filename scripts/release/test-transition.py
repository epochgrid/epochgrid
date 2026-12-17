#!/usr/bin/env python3
"""Compatibility policy for independently verified deployment records."""
import unittest
from transition import review


class TransitionTests(unittest.TestCase):
    def setUp(self):
        self.bundle = 'sha256:' + 'a' * 64
        self.image = 'sha256:' + 'b' * 64
        self.release = dict(schema=1, identity=dict(repository='epochgrid/epochgrid', commit='c' * 40),
                            assets=[dict(role='archive', sha256=self.bundle[7:])],
                            image=dict(registry_digest=self.image))
        self.record = review(self.release, self.image, self.image, [self.bundle], None)

    def test_same_release_restart(self):
        self.assertEqual(review(self.release, self.image, self.image, [self.bundle], self.record), self.record)

    def test_other_release_at_any_role(self):
        for index in range(4):
            roles = [self.image, self.image, self.bundle, self.bundle]
            roles[index] = 'sha256:' + 'd' * 64
            with self.subTest(index=index), self.assertRaises(ValueError):
                review(self.release, roles[0], roles[1], roles[2:], None)

    def test_original_inventory_required_for_restart(self):
        for previous in (dict(self.record, commit='e' * 40), dict(self.record, control=self.bundle),
                         dict(self.record, clients=[]), {}):
            with self.assertRaises(ValueError):
                review(self.release, self.image, self.image, [self.bundle], previous)


if __name__ == '__main__':
    unittest.main()
