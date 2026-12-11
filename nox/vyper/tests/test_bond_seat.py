# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Jury seats on NoxMachineBond (review J1). A seat is taken against the
bond as it stood when the epoch began and reserves it: a machine is not
seated twice in an epoch beyond that bond. What its free bond cannot lock
when it is seated is owed, paid first from any bond that frees; a lost seat
takes the owed part too, as debt, once bond frees; and the owner cannot
withdraw while anything is owed. Hiding bond in other locks after a draw
seed is public then buys nothing."""

import boa
import pytest

from bond_kit import MIN_BOND, Kit

EPOCH = 7200


@pytest.fixture
def k(token):
    return Kit(token)


def ready(k, bond):
    """A machine registered with `bond`, seatable: one epoch on."""
    mid = k.register(0, bond)
    boa.env.time_travel(blocks=EPOCH)
    return mid


def test_a_seat_reserves_the_bond_of_the_epoch_start(k):
    seat = k.b.seatLock()
    mid = ready(k, MIN_BOND + seat // 2)
    n = 0
    with boa.env.prank(k.jury):
        while k.b.drawable(mid, seat):
            k.b.seat(mid, seat)
            n += 1
        # Seats are counted against the epoch-start bond, never past it.
        assert n == (MIN_BOND + seat // 2) // seat
        with boa.reverts("not drawable"):
            k.b.seat(mid, seat)
    boa.env.time_travel(blocks=EPOCH)
    assert not k.b.drawable(mid, seat), "the next epoch starts from what is free then"


def test_a_lock_after_the_seed_leaves_a_debt_and_the_lost_seat_is_taken_whole(k):
    seat = k.b.seatLock()
    mid = ready(k, 2 * MIN_BOND)
    # After the seed is public the owner hides all but half a seat of its
    # free bond in another lock; the seat still stands.
    k.reg.lock(k.b.address, mid, 2 * MIN_BOND - seat // 2)
    with boa.env.prank(k.jury):
        k.b.seat(mid, seat)
        assert k.b.owingOf(mid) == (seat - seat // 2, 0)
        winner = boa.env.generate_address("winner")
        assert k.b.forfeit([mid], seat, [winner]) == seat // 2
    assert k.b.owingOf(mid) == (0, seat - seat // 2)
    k.reg.unlock(k.b.address, mid, 2 * MIN_BOND - seat // 2)
    assert k.b.owingOf(mid) == (0, 0)
    assert k.b.machineOf(mid)[9] == 2 * MIN_BOND - seat, "the full seat lock is lost"


def test_an_honest_juror_with_a_shortfall_is_made_whole(k):
    seat = k.b.seatLock()
    mid = ready(k, 2 * MIN_BOND)
    k.reg.lock(k.b.address, mid, 2 * MIN_BOND)
    with boa.env.prank(k.jury):
        k.b.seat(mid, seat)
    assert k.b.owingOf(mid) == (seat, 0)
    k.reg.unlock(k.b.address, mid, 2 * MIN_BOND)
    assert k.b.owingOf(mid) == (0, 0) and k.b.machineOf(mid)[10] == seat
    with boa.env.prank(k.jury):
        k.b.unseat(mid, seat)
    assert k.b.machineOf(mid)[10] == 0 and k.b.machineOf(mid)[9] == 2 * MIN_BOND


def test_an_exit_is_blocked_while_anything_is_owed(k):
    seat = k.b.seatLock()
    mid = ready(k, 2 * MIN_BOND)
    owner = k.b.ownerOf(mid)
    k.reg.lock(k.b.address, mid, 2 * MIN_BOND)
    with boa.env.prank(k.jury):
        k.b.seat(mid, seat)
    with boa.env.prank(owner):
        k.b.requestExit(mid)
    boa.env.time_travel(seconds=22 * 86400)
    k.reg.unlock(k.b.address, mid, 2 * MIN_BOND)
    with boa.env.prank(owner), boa.reverts("still locked"):
        k.b.withdrawBond(mid)
    with boa.env.prank(k.jury):
        k.b.unseat(mid, seat)
    with boa.env.prank(owner):
        k.b.withdrawBond(mid)
    assert k.b.owingOf(mid) == (0, 0)


def test_other_locks_cannot_take_bond_owed_to_a_seat(k):
    seat = k.b.seatLock()
    mid = ready(k, 2 * MIN_BOND)
    k.reg.lock(k.b.address, mid, 2 * MIN_BOND - seat // 2)
    with boa.env.prank(k.jury):
        k.b.seat(mid, seat)
    with boa.reverts("bond too small"):
        k.reg.lock(k.b.address, mid, 1)


def test_only_the_jury_seats_and_unseats(k):
    seat = k.b.seatLock()
    mid = ready(k, 2 * MIN_BOND)
    with boa.reverts("not jury"):
        k.b.seat(mid, seat)
    with boa.reverts("not jury"):
        k.b.unseat(mid, seat)
