# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# Test harness: batches of subtree insertions closed by one root, and a seeded
# frontier for testing full and deep states.

import shield_tree as tree

initializes: tree

exports: (tree.count, tree.known)


@deploy
def __init__():
    tree.__init__()


@external
def batch(cms: DynArray[bytes32[3], 32]) -> bytes32:
    for c: bytes32[3] in cms:
        tree.insert(c[0], c[1], c[2])
    return tree.close()


@external
def seed(n: uint256, nodes: DynArray[bytes32, 30]):
    """Sets the frontier as if n subtrees had been inserted (tests only)."""
    tree.count = n
    for i: uint256 in range(30):
        if i == len(nodes):
            break
        tree.branch[i] = nodes[i]
