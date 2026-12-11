# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The note tree of the shielded pool (src/shield_tree.vy): every root a batch
closes equals the root of a reference tree over the same subtrees, the empty root
is known, and the last slot and a full tree behave."""

import os

import boa
from eth_hash.auto import keccak
from hypothesis import given, settings, strategies as st

from conftest import load

LEVELS = 30
Z = [bytes(32)]
for _ in range(32):
    Z.append(keccak(Z[-1] + Z[-1]))


def subtree(c):
    return keccak(keccak(c[0] + c[1]) + keccak(c[2] + bytes(32)))


def reference_root(subtrees):
    """The root of the full height-32 tree whose first leaves are these subtrees."""
    nodes = list(subtrees)
    for i in range(LEVELS):
        if len(nodes) % 2:
            nodes.append(Z[2 + i])
        nodes = [keccak(nodes[j] + nodes[j + 1]) for j in range(0, len(nodes), 2)] or [Z[3 + i]]
    return nodes[0] if subtrees else Z[32]


def test_empty_root_is_known():
    h = load("shield_tree_harness.vy")
    assert h.known(Z[32]) and h.count() == 0
    assert reference_root([]) == Z[32]


@settings(max_examples=40, deadline=None)
@given(st.lists(st.integers(1, 12), min_size=1, max_size=6))
def test_batches_close_to_the_reference_root(sizes):
    h = load("shield_tree_harness.vy")
    inserted = []
    for n in sizes:
        cms = [[os.urandom(32) for _ in range(3)] for _ in range(n)]
        root = h.batch(cms)
        inserted += [subtree(c) for c in cms]
        assert root == reference_root(inserted)
        assert h.known(root) and h.count() == len(inserted)


def test_last_slot_and_full_tree():
    h = load("shield_tree_harness.vy")
    front = [os.urandom(32) for _ in range(LEVELS)]
    h.seed(2**30 - 1, front)
    c = [os.urandom(32) for _ in range(3)]
    node = subtree(c)
    for f in front:
        node = keccak(f + node)
    assert h.batch([c]) == node, "the last subtree closes the full tree"
    assert h.known(node) and h.count() == 2**30
    with boa.reverts("tree full"):
        h.batch([c])
    assert h.batch([]) == node, "a full tree closes to its root"
