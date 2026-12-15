"""Binary SHA-256 Merkle root over sorted leaves, with tamper detection.

Odd levels duplicate their last node (Bitcoin-style). Leaves are sorted by key
so the root does not depend on insertion order.
"""

from __future__ import annotations

import hashlib
from typing import Mapping


def leaf_hash(key: str, value: bytes) -> bytes:
    # Domain-separate leaves from inner nodes to block second-preimage tricks.
    return hashlib.sha256(b"\x00" + key.encode("utf-8") + b"\x1f" + value).digest()


def _node_hash(left: bytes, right: bytes) -> bytes:
    return hashlib.sha256(b"\x01" + left + right).digest()


def merkle_root(entries: Mapping[str, bytes]) -> str:
    """Hex root for ``entries``. The empty tree hashes to sha256(b"")."""
    if not entries:
        return hashlib.sha256(b"").hexdigest()
    level = [leaf_hash(k, entries[k]) for k in sorted(entries)]
    while len(level) > 1:
        if len(level) % 2 == 1:
            level.append(level[-1])
        level = [_node_hash(level[i], level[i + 1]) for i in range(0, len(level), 2)]
    return level[0].hex()


def verify(entries: Mapping[str, bytes], expected_root: str) -> bool:
    """True if ``entries`` still hash to ``expected_root``."""
    return merkle_root(entries) == expected_root.lower()
