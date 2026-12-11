# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Who may top up a bond, and what a top up does to bond still warming.

A top up restarts the warmup of the bond of a machine that is still
warming. While anyone could top up any machine, a stranger who added one
wei to each new machine every six days kept every one of them out of the
draw, so no jury formed and no challenge or audit was taken, for one wei
and gas a machine a week. Only the owner or the operator of a machine tops
it up now, and bond whose warmup has passed is warmed by the top up, so
new bond never delays it."""

import boa
import pytest

from bond_kit import MIN_BOND, drawn
from tpm_world_kit import DAY, World

N = 27


@pytest.fixture
def w(token):
    return World(token)


def funded(w, who, amount):
    w.token.mint(who, amount)
    with boa.env.prank(who):
        w.token.approve(w.b.address, amount)
    return who


def test_a_stranger_cannot_top_up_and_the_machines_warm(w):
    mids = [w.join(i) for i in range(N)]
    stranger = funded(w, boa.env.generate_address("stranger"), 10**6)
    for week in range(5):
        w.travel(seconds=6 * DAY)
        for m in mids:
            with boa.env.prank(stranger), boa.reverts("not owner"):
                w.b.topUpBond(m, 1)
    for m in mids:
        w.b.warm(m)
    w.next_epoch()
    assert all(drawn(w.b, m) == MIN_BOND for m in mids)
    assert w.b.juryReady() and w.b.drawWeight() == N * MIN_BOND
    assert w.token.balanceOf(stranger) == 10**6, "nothing was taken from the stranger"


def test_the_owner_and_the_operator_top_up(w):
    mid = w.join(0, who=boa.env.generate_address("owner"))
    owner = funded(w, w.b.ownerOf(mid), 3)
    operator = funded(w, w.b.operatorOf(mid), 5)
    assert owner != operator
    with boa.env.prank(owner):
        w.b.topUpBond(mid, 3)
    with boa.env.prank(operator):
        w.b.topUpBond(mid, 5)
    assert w.bond_of(mid) == MIN_BOND + 8 and w.b.warming(mid) == MIN_BOND + 8


def test_a_top_up_before_the_warmup_ends_restarts_it_for_its_owner(w):
    mid = w.join(0)
    owner = funded(w, w.b.ownerOf(mid), 1)
    w.travel(seconds=6 * DAY)
    with boa.env.prank(owner):
        w.b.topUpBond(mid, 1)
    w.travel(seconds=2 * DAY)
    with boa.reverts("not warm"):
        w.b.warm(mid)
    w.travel(seconds=5 * DAY)
    w.b.warm(mid)
    assert drawn(w.b, mid) == MIN_BOND + 1


def test_a_top_up_after_the_warmup_warms_the_old_bond_and_waits_on_its_own(w):
    mid = w.join(0)
    owner = funded(w, w.b.ownerOf(mid), 7)
    w.travel(seconds=7 * DAY + 1)
    with boa.env.prank(owner):
        w.b.topUpBond(mid, 7)          # nobody called warm
    assert drawn(w.b, mid) == MIN_BOND, "the bond of the first week is in the draw"
    assert w.b.warming(mid) == 7
    with boa.reverts("not warm"):
        w.b.warm(mid)
    w.travel(seconds=7 * DAY)
    w.b.warm(mid)
    assert drawn(w.b, mid) == MIN_BOND + 7 and w.b.warming(mid) == 0
