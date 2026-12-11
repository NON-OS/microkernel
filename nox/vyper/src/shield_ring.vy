# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The shielded pool note-tree roots
@notice root_k is the Poseidon2 root of the note tree after k transfers;
        root_0 is that of the empty tree, fixed at deployment. Each transfer
        proof shows its own insert takes root_n to root_n+1, with n the
        the count of the pool, so the pool computes no hash: it keeps root_k for
        k >= 1 in slot k mod 8192 of a ring and accepts a membership root
        root_i for count - 8191 <= i <= count, a window every wallet can see
        before it proves: a root stays usable for the next 8,191 transfers.
"""

RING: constant(uint256) = 8192

ring: HashMap[uint256, bytes32]
count: public(uint256)
EMPTY_ROOT: public(immutable(bytes32))


@deploy
def __init__(empty_root: bytes32):
    EMPTY_ROOT = empty_root


@internal
@view
def root_at(i: uint256) -> bytes32:
    """root_i, refused outside the window of the last 8,192 roots."""
    n: uint256 = self.count
    assert i <= n and i + RING > n, "root window"
    if i == 0:
        return EMPTY_ROOT
    return self.ring[i % RING]


@internal
def push(n: uint256, new_root: bytes32):
    """Records root_n+1 after the transfer that inserted at n = count."""
    assert n == self.count, "stale"
    self.ring[(n + 1) % RING] = new_root
    self.count = n + 1


@external
@view
def root(i: uint256) -> bytes32:
    return self.root_at(i)
