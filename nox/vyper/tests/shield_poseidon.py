# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Poseidon2 over Goldilocks, width 8, x^7, and the shielded pool note tree
over it, as a wallet rebuilds it from chain data. The permutation is
NON-OS/STARKs' reference (ref/poseidon2.py), with its constants and vectors
copied into vectors/poseidon2 (see the README there). The tree is binary over
4-lane digests: node(l, r) = the first four lanes of perm(l || r), the zero
leaf [0, 0, 0, 0], height 32; a transfer inserts the subtree
node(node(cm0, cm1), node(cm2, 0)) at position n of the 2**30 slots at
height 2."""

import json
import os

P = 2**64 - 2**32 + 1
HERE = os.path.dirname(os.path.abspath(__file__))
VEC = os.path.join(HERE, "vectors", "poseidon2")


def _constants():
    ext0, ext1, internal, diag = [[0] * 8 for _ in range(4)], [[0] * 8 for _ in range(4)], [0] * 22, [0] * 8
    for line in open(os.path.join(VEC, "constants.txt")):
        w = line.split()
        if w[0] in ("ext0", "ext1"):
            (ext0 if w[0] == "ext0" else ext1)[int(w[1])][int(w[2])] = int(w[3])
        elif w[0] == "int":
            internal[int(w[1])] = int(w[2])
        else:
            diag[int(w[1])] = int(w[2])
    return ext0, internal, ext1, diag


EXT0, INT, EXT1, DIAG = _constants()


def _m4(x):
    return [(2 * x[0] + 3 * x[1] + x[2] + x[3]) % P, (x[0] + 2 * x[1] + 3 * x[2] + x[3]) % P,
            (x[0] + x[1] + 2 * x[2] + 3 * x[3]) % P, (3 * x[0] + x[1] + x[2] + 2 * x[3]) % P]


def _external(s):
    a, b = _m4(s[:4]), _m4(s[4:])
    return [(2 * a[i] + b[i]) % P for i in range(4)] + [(a[i] + 2 * b[i]) % P for i in range(4)]


def _internal(s):
    t = sum(s) % P
    return [(x * d + t) % P for x, d in zip(s, DIAG)]


def permute(s):
    s = _external(list(s))
    for rc in EXT0:
        s = _external([pow((x + c) % P, 7, P) for x, c in zip(s, rc)])
    for rc in INT:
        s = _internal([pow((s[0] + rc) % P, 7, P)] + s[1:])
    for rc in EXT1:
        s = _external([pow((x + c) % P, 7, P) for x, c in zip(s, rc)])
    return s


def node(left, right):
    return permute(list(left) + list(right))[:4]


ZEROS = [[0, 0, 0, 0]]
for _ in range(32):
    ZEROS.append(node(ZEROS[-1], ZEROS[-1]))


def to_word(limbs):
    """Four limbs, low first, as the 32-byte word the pool stores: BE64(l3)..BE64(l0)."""
    return b"".join(x.to_bytes(8, "big") for x in reversed(limbs))


def from_word(w):
    return [int.from_bytes(w[24 - 8 * i : 32 - 8 * i], "big") for i in range(4)]


class Tree:
    """The note tree as a frontier of subtree roots at heights 2..31."""

    def __init__(self):
        self.count, self.branch = 0, {}

    def insert(self, cm0, cm1, cm2):
        """Inserts the subtree of one transfer; returns the new root as a word."""
        sub = node(node(from_word(cm0), from_word(cm1)), node(from_word(cm2), ZEROS[0]))
        n, x = self.count, sub
        for lvl in range(30):
            if (n >> lvl) & 1 == 0:
                self.branch[lvl] = x
                break
            x = node(self.branch[lvl], x)
        self.count = n + 1
        return self.root()

    def root(self):
        n, r = self.count, ZEROS[2]
        for lvl in range(30):
            r = node(self.branch[lvl], r) if (n >> lvl) & 1 else node(r, ZEROS[2 + lvl])
        return to_word(r)


def check_vectors():
    v = json.load(open(os.path.join(VEC, "vectors.json")))
    assert all(permute(c["in"]) == c["out"] for c in v["permute"])
    assert all(node(c["l"], c["r"]) == c["out"] for c in v["compress"])
    assert ZEROS == v["zeros"] and ZEROS[32] == v["empty_root_height_32"]
