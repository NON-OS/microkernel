# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The edges of the seat paths in src/bond_slash.vy (review J1): a forfeit
of one wei, of a seat owed whole, of an exiting machine and of a slashed
one; owed and debt of one wei; free bond a top up brings, which the next
`settleOwing` or forfeit takes; the remainder of an uneven share; and
the bound of five on losers and winners."""

import boa
import pytest
from eth.exceptions import Revert
from eth_abi import encode
from eth_utils import keccak

from bond_kit import MIN_BOND, Kit

EPOCH = 7200


@pytest.fixture
def k(token):
    return Kit(token)


def ready(k, i=0, bond=2 * MIN_BOND):
    mid = k.register(i, bond)
    boa.env.time_travel(blocks=EPOCH)
    return mid


def seated(k, free, i=0):
    """A machine seated once, `free` of its bond left free for the seat."""
    seat = k.b.seatLock()
    mid = ready(k, i)
    k.reg.lock(k.b.address, mid, 2 * MIN_BOND - free)
    with boa.env.prank(k.jury):
        k.b.seat(mid, seat)
    return mid, seat


def top_up(k, mid, amount):
    op = k.b.operatorOf(mid)
    k.token.mint(op, amount)
    with boa.env.prank(op):
        k.token.approve(k.b.address, amount)
        k.b.topUpBond(mid, amount)


def pot(k):
    return k.b.reserved() + k.b.undistributed()


def named(k, name):
    return [x for x in k.b.get_logs() if type(x).__name__ == name]


def test_a_forfeit_of_one_wei_is_taken_and_credited(k):
    mid, seat = seated(k, 2 * MIN_BOND)
    w = boa.env.generate_address("winner")
    active = k.b.totalActiveBond()
    with boa.env.prank(k.jury):
        assert k.b.forfeit([mid], 1, [w]) == 1
    assert [(x.machineId, x.bond, x.locked) for x in named(k, "BondChanged")] == [
        (mid, 2 * MIN_BOND - 1, seat - 1)]
    m = k.b.machineOf(mid)
    assert (m[9], m[10], k.b.credit(w)) == (2 * MIN_BOND - 1, seat - 1, 1)
    assert k.b.totalActiveBond() == active - 1


def test_a_seat_owed_whole_is_forfeit_as_debt_with_no_cut(k):
    mid, seat = seated(k, 0)
    with boa.env.prank(k.jury):
        assert k.b.forfeit([mid], seat, [k.outside]) == 0
        assert named(k, "Forfeited") == []
    assert k.b.owingOf(mid) == (0, seat)


def test_an_exiting_machine_loses_its_seat(k):
    mid, seat = seated(k, 2 * MIN_BOND)
    with boa.env.prank(k.b.ownerOf(mid)):
        k.b.requestExit(mid)
    with boa.env.prank(k.jury):
        assert k.b.forfeit([mid], seat, [k.outside]) == seat
    assert k.b.machineOf(mid)[9] == 2 * MIN_BOND - seat


def test_a_slashed_loser_gives_nothing(k):
    # A second machine stays active, so a wei handed on is not burned.
    mid, seat = seated(k, 2 * MIN_BOND)
    ready(k, 1)
    with boa.env.prank(k.settlement):
        k.b.slashFor(mid, k.outside)
    before = pot(k)
    k.b.settleOwing(mid)
    with boa.env.prank(k.jury):
        assert k.b.forfeit([mid], seat, [k.outside]) == 0
    assert pot(k) == before


def test_an_owed_wei_is_paid_and_a_debt_wei_taken(k):
    mid, _ = seated(k, k.b.seatLock() - 1)
    assert k.b.owingOf(mid) == (1, 0)
    top_up(k, mid, 1)
    k.b.settleOwing(mid)
    assert k.b.owingOf(mid) == (0, 0) and named(k, "Forfeited") == []
    mid, _ = seated(k, k.b.seatLock() - 1, i=1)
    with boa.env.prank(k.jury):
        assert k.b.forfeit([mid], 1, [k.outside]) == 0
    assert k.b.owingOf(mid) == (0, 1)
    top_up(k, mid, 1)
    before = pot(k)
    k.b.settleOwing(mid)
    assert k.b.owingOf(mid) == (0, 0) and pot(k) - before == 1


@pytest.mark.parametrize("extra", [1, 7])
def test_settle_pays_the_owed_then_takes_debt_from_a_top_up(k, extra):
    mid, seat = seated(k, 0)
    q = seat // 4
    with boa.env.prank(k.jury):
        k.b.forfeit([mid], q, [k.outside])
    assert k.b.owingOf(mid) == (seat - q, q)
    top_up(k, mid, seat - q + extra)
    before = pot(k)
    k.b.settleOwing(mid)
    assert k.b.owingOf(mid) == (0, q - extra)
    assert pot(k) - before == extra
    assert k.b.machineOf(mid)[9] == 2 * MIN_BOND + seat - q


def test_a_top_up_short_of_the_owed_pays_only_itself(k):
    mid, seat = seated(k, 0)
    top_up(k, mid, seat // 2)
    k.b.settleOwing(mid)
    assert k.b.owingOf(mid) == (seat - seat // 2, 0) and named(k, "Forfeited") == []


def test_a_forfeit_takes_debt_from_free_bond_the_same_call(k):
    mid, seat = seated(k, 0)
    top_up(k, mid, seat // 2)
    w = boa.env.generate_address("winner")
    with boa.env.prank(k.jury):
        assert k.b.forfeit([mid], seat, [w]) == seat // 2
    assert k.b.credit(w) == seat // 2 and k.b.owingOf(mid) == (0, seat - seat // 2)


def test_the_remainder_of_an_uneven_share_goes_to_the_active_bonds(k):
    ready(k, 1)
    mid, _ = seated(k, 2 * MIN_BOND)
    a, b = boa.env.generate_address("a"), boa.env.generate_address("b")
    before = pot(k)
    with boa.env.prank(k.jury):
        assert k.b.forfeit([mid], 7, [a, b]) == 7
    assert (k.b.credit(a), k.b.credit(b)) == (3, 3)
    assert pot(k) - before == 1


@pytest.mark.parametrize("losers,winners", [(6, 1), (1, 6)])
def test_six_losers_or_winners_are_past_the_bound(k, losers, winners):
    sel = keccak(b"forfeit(bytes32[],uint256,address[])")[:4]

    def call(n_l, n_w):
        data = sel + encode(["bytes32[]", "uint256", "address[]"],
                            [[b"\x09" * 32] * n_l, 1, [k.outside] * n_w])
        return boa.env.raw_call(k.b.address, sender=k.jury, data=data)

    assert call(5, 5).output == b"\x00" * 32
    with pytest.raises(Revert):
        call(losers, winners)
