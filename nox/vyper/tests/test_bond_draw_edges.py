# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The jury draw tree at its epoch edge: a write is hidden from reads up
to the last block of its epoch and seen from the first block of the next,
which fixes the epoch at exactly 7200 blocks."""

import boa

from conftest import load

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
