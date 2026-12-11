# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A Python mirror of nox_verify v4 shared-path walk (NON-OS/STARKs at
a41bb8bb0dac, nonos-stark/src/merkle/multi.rs `expand` and merkle/hash.rs,
the 32-byte digest build), the oracle the Vyper walk is tested against.
`root` returns the root a stream implies for a set of opened leaves, or None
where `expand` refuses."""

from eth_hash.auto import keccak

LEAF_WIDE = b"NONOS-STARK-MERKLE-LEAF-WIDE"
LEAF_EXT = b"NONOS-STARK-MERKLE-LEAF-EXT"
LEAF_OCT = b"NONOS-STARK-MERKLE-LEAF-OCT"
LEAF_PERIODIC = b"NONOS-STARK-PERIODIC-WIDE"
NODE = b"NONOS-STARK-MERKLE-NODE"


def node(left, right):
    return keccak(NODE + left + right)


def leaf(domain, raw):
    """A leaf over field words already in their wire form, 8 bytes little
    endian each: the hash reads exactly those bytes."""
    return keccak(domain + raw)


def root(depth, leaves, stream):
    """`leaves` pairs an index with its leaf digest, in any order."""
    if not leaves:
        return None
    known = {}
    for i, d in leaves:
        if i >> depth:
            return None
        if known.setdefault(i, d) != d:
            return None
    nxt = 0
    for _ in range(depth):
        level = dict(known)
        for i in sorted(known):
            if i ^ 1 not in known:
                if nxt >= len(stream):
                    return None
                level[i ^ 1] = stream[nxt]
                nxt += 1
        known = {i >> 1: node(level[i & ~1], level[i | 1]) for i in sorted(level)}
    if nxt != len(stream) or list(known) != [0]:
        return None
    return known[0]


def stream_len(depth, indices):
    level, n = sorted(set(indices)), 0
    for _ in range(depth):
        s = set(level)
        n += sum(1 for i in level if i ^ 1 not in s)
        level = sorted({i >> 1 for i in level})
    return n
