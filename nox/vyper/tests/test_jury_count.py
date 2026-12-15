# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The draw count and draw block of src/jury_state.vy (review J2) on chosen
count words: the base of a word tagged this epoch, the losses of the
epoch, the genesis class while it counts and after, a count that losses
exhaust, a draw block that crosses into the next epoch, and a client the
bond does not name."""

import boa
import pytest

from conftest import load
from market import next_address

EPOCH = 7200
GENESIS, PERIOD = 1_000_000, 1000


def word(live, base, tag):
    return live | base << 112 | tag << 224


@pytest.fixture
def h():
    stub = load("count_bond_stub.vy", next_address(str(boa.env.eoa), 1), boa.env.eoa,
                GENESIS, PERIOD)
    h = load("jury_count_harness.vy", stub.address, boa.env.eoa, [])
    h.stub = stub
    return h


def tag():
    return boa.env.evm.patch.block_number // EPOCH + 1


def counted(h, t, cw, gw, dw):
    h.stub.set_words(cw, gw, dw)
    boa.env.evm.patch.timestamp = t
    return h.draw_count()


@pytest.mark.parametrize("t", [GENESIS + PERIOD, GENESIS + PERIOD + 1])
def test_after_genesis_the_other_class_counts_less_its_losses(h, t):
    T = tag()
    assert counted(h, t, word(20, 30, T), word(4, 6, T), word(2, 1, T)) == 30 - 6 - 2
    assert counted(h, t, word(20, 30, T), word(4, 6, T - 1), word(2, 1, T)) == 30 - 4 - 2
    assert counted(h, t, word(5, 5, T), word(0, 3, T), word(4, 0, T)) == 0


def test_while_genesis_lasts_every_slot_counts_less_every_loss(h):
    T = tag()
    t = GENESIS + PERIOD - 1
    assert counted(h, t, word(20, 30, T), word(4, 6, T), word(2, 1, T)) == 30 - 2 - 1
    assert counted(h, t, word(2, 2, T), 0, word(2, 1, T)) == 0


def test_a_draw_block_that_would_cross_an_epoch_starts_the_next(h):
    n = boa.env.evm.patch.block_number
    boa.env.time_travel(blocks=(n // EPOCH + 1) * EPOCH - 3 - n)
    start = (boa.env.evm.patch.block_number // EPOCH + 1) * EPOCH
    assert h.draw_block() == start + 5
    boa.env.time_travel(blocks=10)
    assert h.draw_block() == boa.env.evm.patch.block_number + 5


def test_a_client_the_bond_does_not_name_is_refused():
    stub = load("count_bond_stub.vy", next_address(str(boa.env.eoa), 1), boa.env.eoa, 0, 0)
    named = boa.env.generate_address("named")
    stub.set_client(named)
    load("jury_count_harness.vy", stub.address, boa.env.eoa, [named])
    stub = load("count_bond_stub.vy", next_address(str(boa.env.eoa), 1), boa.env.eoa, 0, 0)
    with boa.reverts("not paired"):
        load("jury_count_harness.vy", stub.address, boa.env.eoa,
             [boa.env.generate_address("stranger")])
