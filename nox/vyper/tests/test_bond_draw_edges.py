# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The jury draw tree at its edges. A write is hidden from reads up to
the last block of its epoch and seen from the first block of the next,
which fixes the epoch at exactly 7200 blocks. A target equal to the
weight below a slot lands in that slot, never the one before it, and
an empty slot is never drawn. A removal outside the tree is refused as
an addition is. A genesis machine that exits takes its slot out of the
live genesis count."""

import boa

from bond_kit import Kit, MIN_BOND
from conftest import load

CAP = 2**20
VALUE_MAX = 2**112 - 1
EPOCH = 7200


def test_a_write_is_seen_from_the_first_block_of_the_next_epoch():
    h = load("bond_draw_harness.vy")
    boa.env.time_travel(blocks=EPOCH - boa.env.evm.patch.block_number % EPOCH)
    h.add(8, 5)
    boa.env.time_travel(blocks=EPOCH - 1)
    assert h.drawTotal() == 0
    boa.env.time_travel(blocks=1)
    assert boa.env.evm.patch.block_number % EPOCH == 0
    assert h.drawTotal() == 5 and h.find(4) == 8


def test_every_target_lands_in_the_slot_whose_weight_covers_it():
    h = load("bond_draw_harness.vy")
    weights = {1: 5, 2: 0, 3: 7, CAP: 11}
    for slot, w in weights.items():
        h.add(slot, w)
    boa.env.time_travel(blocks=EPOCH)
    below = 0
    for slot, w in weights.items():
        for t in range(below, below + w):
            assert h.find(t) == slot, t
        below += w
    with boa.reverts("target"):
        h.find(below)


def test_a_removal_outside_the_tree_is_refused():
    h = load("bond_draw_harness.vy")
    for bad in (0, CAP + 1):
        with boa.reverts("slot"):
            h.sub(bad, 0)


def test_a_genesis_machine_that_exits_leaves_the_live_genesis_count(token):
    k = Kit(token, genesis=True)
    mid = k.register(0, 2 * MIN_BOND, anchor=bytes(32))
    boa.env.time_travel(seconds=k.b.warmAt(mid) - boa.env.evm.patch.timestamp)
    k.b.warm(mid)
    live = [w & VALUE_MAX for w in k.b.drawCounts()[:2]]
    assert live == [1, 1]
    with boa.env.prank(k.b.ownerOf(mid)):
        k.b.requestExit(mid)
    live = [w & VALUE_MAX for w in k.b.drawCounts()[:2]]
    assert live == [0, 0]
