import unittest
from itertools import product

from examples.tagged_frame import add_marker, retag


class FrameTests(unittest.TestCase):
    def test_empty_and_fixed_cases(self):
        self.assertIsNone(retag(7, ()))
        self.assertEqual(add_marker(7, ()), (7,))
        self.assertEqual(retag(7, (2, 4, 9)), (7, 4, 9))

    def test_payload_preservation(self):
        for n in range(9):
            for payload in product((0, 1), repeat=n):
                original = add_marker(9, payload)
                for marker in (0, 7, 2**32 - 1):
                    changed = retag(marker, original)
                    self.assertIsNotNone(changed)
                    self.assertEqual(len(changed), n + 1)
                    self.assertEqual(changed[0], marker)
                    self.assertEqual(changed[1:], payload)
                    self.assertEqual(original[0], 9)
