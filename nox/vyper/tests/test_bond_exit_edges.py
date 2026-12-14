# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The edges of src/bond_exit.vy that the path tests pass over: the bond a
top up logs, a warm with nothing warming, the bond left on a closed
machine, a withdrawal of no credit, and the hold an open TPM challenge
puts on a withdrawal (review B13)."""

import boa
import pytest

from bond_kit import MIN_BOND, Kit

DAY = 86400
CLOSED = 3

HOLD = """
# pragma version 0.4.3
held: HashMap[bytes32, address]

@external
def hold(mid: bytes32, who: address):
    self.held[mid] = who

@view
@external
def challengeOf(mid: bytes32) -> address:
    return self.held[mid]
"""


@pytest.fixture
def k(token):
    return Kit(token)


def exited(k, mid):
    owner = k.b.ownerOf(mid)
    with boa.env.prank(owner):
        k.b.requestExit(mid)
    boa.env.time_travel(seconds=21 * DAY)
    return owner


def test_a_top_up_logs_the_bond_it_leaves(k):
    mid = k.register(0)
    op = k.b.operatorOf(mid)
    k.token.mint(op, 7)
    with boa.env.prank(op):
        k.token.approve(k.b.address, 7)
        k.b.topUpBond(mid, 7)
    logs = [x for x in k.b.get_logs() if type(x).__name__ == "BondChanged"]
    assert [(x.machineId, x.bond) for x in logs] == [(mid, MIN_BOND + 7)]
    assert k.b.machineOf(mid)[9] == MIN_BOND + 7


def test_a_warm_with_nothing_warming_is_refused(k):
    mid = k.register(0)
    boa.env.time_travel(seconds=7 * DAY)
    k.b.warm(mid)
    assert k.b.warming(mid) == 0
    with boa.reverts("nothing warming"):
        k.b.warm(mid)


def test_a_closed_machine_keeps_no_bond_and_no_credit_twice(k):
    mid = k.register(0)
    owner = exited(k, mid)
    with boa.env.prank(owner):
        k.b.withdrawBond(mid)
    m = k.b.machineOf(mid)
    assert (m[3], m[9], k.b.credit(owner)) == (CLOSED, 0, MIN_BOND)
    with boa.env.prank(owner):
        k.b.withdrawCredit(owner)
        with boa.reverts("nothing to withdraw"):
            k.b.withdrawCredit(owner)
    assert k.token.balanceOf(owner) == MIN_BOND


def test_an_open_tpm_challenge_holds_the_withdrawal_and_its_end_frees_it(token):
    hold = boa.loads(HOLD)
    k = Kit(token, tpm_challenge=hold.address)
    mid = k.register(0)
    owner = exited(k, mid)
    hold.hold(mid, boa.env.generate_address("challenger"))
    with boa.env.prank(owner), boa.reverts("challenged"):
        k.b.withdrawBond(mid)
    hold.hold(mid, "0x" + "00" * 20)
    with boa.env.prank(owner):
        k.b.withdrawBond(mid)
    assert k.b.credit(owner) == MIN_BOND
