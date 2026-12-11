# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The jury draw weights by machine slot
@notice A Fenwick tree over slots 1..CAPACITY holding each machine warmed
        bond, as the DrawTree of the reference: adding, removing and sampling by
        weight each cost at most DEPTH + 1 storage operations. `_find` gives
        the slot whose cumulative range holds a target below the total:
        prefix(slot - 1) <= target < prefix(slot). Refuses with "slot" a
        slot outside the tree and with "target" a target not below the total.
"""

DEPTH: constant(uint256) = 20
CAPACITY: constant(uint256) = 2**DEPTH

node: HashMap[uint256, uint256]
drawTotal: public(uint256)


@internal
@pure
def _low(i: uint256) -> uint256:
    """The lowest set bit of i."""
    return i & unsafe_sub(0, i)


@internal
def _add(slot: uint256, amount: uint256):
    assert slot != 0 and slot <= CAPACITY, "slot"
    self.drawTotal += amount
    i: uint256 = slot
    for _: uint256 in range(DEPTH + 1):
        if i > CAPACITY:
            break
        self.node[i] += amount
        i += self._low(i)


@internal
def _sub(slot: uint256, amount: uint256):
    assert slot != 0 and slot <= CAPACITY, "slot"
    self.drawTotal -= amount
    i: uint256 = slot
    for _: uint256 in range(DEPTH + 1):
        if i > CAPACITY:
            break
        self.node[i] -= amount
        i += self._low(i)


@internal
@view
def _find(target: uint256) -> uint256:
    assert target < self.drawTotal, "target"
    pos: uint256 = 0
    rest: uint256 = target
    step: uint256 = CAPACITY
    for _: uint256 in range(DEPTH + 1):
        nxt: uint256 = pos + step
        if nxt <= CAPACITY and self.node[nxt] <= rest:
            pos = nxt
            rest -= self.node[nxt]
        step >>= 1
    return pos + 1


@internal
@view
def _prefix(slot: uint256) -> uint256:
    assert slot != 0 and slot <= CAPACITY, "slot"
    total: uint256 = 0
    i: uint256 = slot
    for _: uint256 in range(DEPTH + 1):
        if i == 0:
            break
        total += self.node[i]
        i -= self._low(i)
    return total
