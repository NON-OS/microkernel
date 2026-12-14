# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The ledger and pool modules: the cap schedule, the credits of a settlement,
pull payouts, exact pool shares, rolling an unweighted pool and refusing a
token that charges a transfer fee."""

import boa
import pytest

import spec
from conftest import CAP_CEILING, CAP_START, EPOCH, YEAR, fund, load

A = boa.env.generate_address("payee")
C = boa.env.generate_address("creator")
W1 = boa.env.generate_address("worker1")
W2 = boa.env.generate_address("worker2")
BUYER = boa.env.generate_address("buyer")


def test_cap_doubles_yearly_to_ceiling(ledger):
    g = boa.env.evm.patch.timestamp
    for t in [g, g + 1, g + YEAR - 1, g + YEAR, g + 3 * YEAR + 5, g + 9 * YEAR,
              g + 10 * YEAR, g + 300 * YEAR, g + 2**64]:
        assert ledger.cap_at(t) == spec.cap_at(CAP_START, CAP_CEILING, g, t)
    assert ledger.cap() == CAP_START


def test_hold_over_cap_reverts(token, ledger):
    fund(token, ledger, BUYER, CAP_START + 1)
    with boa.env.prank(BUYER):
        ledger.hold(CAP_START)
        with boa.reverts("over cap"):
            ledger.hold(1)
    boa.env.time_travel(seconds=YEAR)
    with boa.env.prank(BUYER):
        ledger.hold(1)
    assert ledger.held() == CAP_START + 1


def test_settle_credits_exact_parts(token, ledger, team):
    amount = 123_456_789_012_345_678_901
    fund(token, ledger, BUYER, amount)
    with boa.env.prank(BUYER):
        ledger.hold(amount)
    ledger.settle(amount, A, C, W1)
    fee, work, creators, t = spec.split(amount)
    assert ledger.credit(A) == amount - fee
    assert ledger.credit(team) == t
    assert ledger.pool_pot(0, 1) == work and ledger.pool_pot(0, 2) == creators
    assert ledger.held() == 0
    assert token.balanceOf(ledger.address) == ledger.total_credit() + ledger.pooled()


def test_withdraw_pays_only_own_credit(token, ledger, team):
    fund(token, ledger, BUYER, 10**21)
    with boa.env.prank(BUYER):
        ledger.hold(10**21)
    ledger.settle(10**21, A, C, W1)
    dest = boa.env.generate_address("dest")
    with boa.env.prank(A):
        ledger.withdraw_credit(dest)
        with boa.reverts("nothing to withdraw"):
            ledger.withdraw_credit(dest)
    assert token.balanceOf(dest) == 10**21 - 10**20
    assert ledger.credit(team) == 3 * 10**19


def test_pool_pays_out_exactly(token, ledger):
    fund(token, ledger, BUYER, 3 * 10**18 + 7)
    with boa.env.prank(BUYER):
        ledger.hold(3 * 10**18 + 7)
    ledger.settle(10**18 + 3, A, C, W1)
    ledger.settle(2 * 10**18 + 4, A, C, W2)
    with boa.reverts("epoch not over"):
        ledger.claim_pool(1, 0, W1)
    boa.env.time_travel(seconds=EPOCH)
    pot = ledger.pool_pot(0, 1)
    for w in (W1, W2):
        with boa.env.prank(w):
            ledger.claim_pool(1, 0, w)
    assert token.balanceOf(W1) + token.balanceOf(W2) == pot
    with boa.env.prank(C):
        ledger.claim_pool(2, 0, C)
    assert token.balanceOf(C) == ledger.pool_pot(0, 2)
    assert ledger.pooled() == 0


def test_unweighted_pool_rolls_forward(token, ledger):
    fund(token, ledger, BUYER, 10**18)
    with boa.env.prank(BUYER):
        ledger.hold(10**18)
    ledger.settle(10**18, A, C, "0x" + "00" * 20)
    with boa.reverts("epoch not over"):
        ledger.roll_pool(1, 0)
    boa.env.time_travel(seconds=EPOCH)
    pot = ledger.pool_pot(0, 1)
    with boa.reverts("pool has weight"):
        ledger.roll_pool(2, 0)
    ledger.roll_pool(1, 0)
    assert ledger.pool_pot(1, 1) == pot and ledger.pool_pot(0, 1) == 0


def test_fee_token_refused(team):
    taxed = load("token.vy", 100)
    led = load("ledger_harness.vy", taxed.address, team, CAP_START, CAP_CEILING)
    fund(taxed, led, BUYER, 10**18)
    with boa.env.prank(BUYER), boa.reverts("fee charged"):
        led.hold(10**18)


@pytest.mark.parametrize("args", [(0, 1), (2, 1)])
def test_constructor_rejects_bad_cap(token, team, args):
    with boa.reverts("bad cap"):
        load("ledger_harness.vy", token.address, team, *args)


def test_cap_boundaries_across_a_doubling(token, ledger):
    """Exactly at the cap holds, one wei over reverts, one second before
    the first year the cap is unchanged, and at the year it doubles."""
    g = boa.env.evm.patch.timestamp
    fund(token, ledger, BUYER, 2 * CAP_START + 1)
    with boa.env.prank(BUYER):
        ledger.hold(CAP_START)
        with boa.reverts("over cap"):
            ledger.hold(1)
    boa.env.evm.patch.timestamp = g + YEAR - 1
    assert ledger.cap() == CAP_START
    with boa.env.prank(BUYER), boa.reverts("over cap"):
        ledger.hold(1)
    boa.env.evm.patch.timestamp = g + YEAR
    assert ledger.cap() == 2 * CAP_START
    with boa.env.prank(BUYER):
        ledger.hold(CAP_START)
        with boa.reverts("over cap"):
            ledger.hold(1)
    assert ledger.held() == 2 * CAP_START


def test_ceiling_holds_after_saturation(token, team):
    led = load("ledger_harness.vy", token.address, team, 3, 10)
    g = boa.env.evm.patch.timestamp
    assert [led.cap_at(g + k * YEAR) for k in range(4)] == [3, 6, 10, 10]
    assert led.cap_at(g + 2**63) == 10
    with boa.reverts("bad cap"):
        load("ledger_harness.vy", token.address, team, 11, 10)


def test_the_cap_at_a_doubling_that_meets_the_ceiling_halved(token, team):
    # cap_start equals cap_ceiling >> d with a low bit in the ceiling: the
    # doubled start, 10, is under the ceiling, 11, and is the cap.
    led = load("ledger_harness.vy", token.address, team, 5, 11)
    g = boa.env.evm.patch.timestamp
    assert [led.cap_at(g + k * YEAR) for k in range(3)] == [5, 10, 11]
    assert [spec.cap_at(5, 11, g, g + k * YEAR) for k in range(3)] == [5, 10, 11]


@pytest.mark.parametrize("amount", [9, 10, 19, 20, 49, 50])
def test_a_fee_of_a_few_wei_is_pooled_to_the_wei(token, ledger, team, amount):
    # amount 10 to 19 takes a fee of 1 wei, all of it to the work pool
    # (team and creator parts round to zero); under 10 there is no fee.
    fund(token, ledger, BUYER, amount)
    with boa.env.prank(BUYER):
        ledger.hold(amount)
    ledger.settle(amount, A, C, W1)
    fee, work, creators, t = spec.split(amount)
    assert ledger.credit(A) == amount - fee
    assert ledger.credit(team) == t
    assert ledger.pool_pot(0, 1) == work and ledger.pool_pot(0, 2) == creators
    assert ledger.pooled() == work + creators
    assert token.balanceOf(ledger.address) == ledger.total_credit() + ledger.pooled()
