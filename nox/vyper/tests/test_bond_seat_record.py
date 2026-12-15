# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The record a machine keeps of its bond at the start of each epoch: a
new epoch starts with no seat reserved, a second touch in the same epoch
keeps the seats already reserved, and bond owed to a seat or in seat
debt counts as held."""

import boa
import pytest

from bond_kit import MIN_BOND, Kit
from test_bond_seat_edges import EPOCH, ready, seated


@pytest.fixture
def k(token):
    return Kit(token)


def test_a_new_epoch_starts_with_no_seat_reserved(k):
    mid = ready(k)
    assert k.b.drawable(mid, 2 * MIN_BOND)
    assert not k.b.drawable(mid, 2 * MIN_BOND + 1)


@pytest.mark.parametrize("epochs", [0, 1])
def test_a_second_touch_in_an_epoch_keeps_its_reserved_seats(k, epochs):
    mid = ready(k)
    held = 0
    for _ in range(epochs):
        k.reg.lock(k.b.address, mid, 1)
        held += 1
        boa.env.time_travel(blocks=EPOCH)
    free = 2 * MIN_BOND - held
    k.reg.lock(k.b.address, mid, MIN_BOND)
    with boa.env.prank(k.jury):
        k.b.seat(mid, MIN_BOND // 2)
    k.reg.lock(k.b.address, mid, 1)
    assert k.b.drawable(mid, free - MIN_BOND // 2)
    assert not k.b.drawable(mid, free - MIN_BOND // 2 + 1)


def test_bond_owed_to_a_seat_counts_as_held(k):
    mid, seat = seated(k, 0)
    assert k.b.owingOf(mid) == (seat, 0)
    with boa.reverts("bond too small"):
        k.reg.lock(k.b.address, mid, 1)


def test_seat_debt_counts_as_held(k):
    mid, seat = seated(k, 0)
    with boa.env.prank(k.jury):
        k.b.forfeit([mid], seat, [k.outside])
    assert k.b.owingOf(mid) == (0, seat)
    with boa.reverts("bond too small"):
        k.reg.lock(k.b.address, mid, 1)
