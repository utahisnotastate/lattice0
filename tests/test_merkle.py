import hashlib
import unittest

from lattice0.merkle import merkle_root, verify


class MerkleTests(unittest.TestCase):
    def setUp(self):
        self.entries = {f"node_{i}": f"payload {i}".encode() for i in range(33)}
        self.root = merkle_root(self.entries)

    def test_deterministic_and_order_independent(self):
        shuffled = dict(reversed(list(self.entries.items())))
        self.assertEqual(merkle_root(shuffled), self.root)

    def test_detects_single_bit_flip(self):
        for key in ("node_0", "node_17", "node_32"):
            tampered = dict(self.entries)
            b = bytearray(tampered[key])
            b[0] ^= 0x01
            tampered[key] = bytes(b)
            with self.subTest(key=key):
                self.assertFalse(verify(tampered, self.root))

    def test_detects_added_and_removed_leaves(self):
        removed = dict(self.entries)
        removed.pop("node_5")
        self.assertFalse(verify(removed, self.root))
        added = dict(self.entries, extra=b"x")
        self.assertFalse(verify(added, self.root))

    def test_key_value_boundary_is_unambiguous(self):
        self.assertNotEqual(merkle_root({"ab": b"c"}), merkle_root({"a": b"bc"}))

    def test_edge_sizes(self):
        self.assertEqual(merkle_root({}), hashlib.sha256(b"").hexdigest())
        self.assertTrue(verify({"only": b"one"}, merkle_root({"only": b"one"})))
        self.assertTrue(verify(self.entries, self.root.upper()))


if __name__ == "__main__":
    unittest.main()
