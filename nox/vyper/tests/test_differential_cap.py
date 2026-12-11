# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The capped draw weight and the jury minimum of the Vyper bond against the
Solidity reference (review J2). Both bonds enrol the same machines with the
same bonds (test_differential_draw.pair); the same calls then go to both: a
top-up, a warm, an exit, a lock and an unlock by the settlement, a forfeit
by the jury. After every call both must hold the same draw weight for each
machine, and from the next epoch on the same total, the same count of
machines with weight and the same answer to juryReady."""

import boa
from hypothesis import HealthCheck, given, settings, strategies as st

import reference
from bond_kit import MIN_BOND, drawn
from conftest import runs
from test_differential_draw import both, pair
from test_jury_epoch import into_fresh_epoch

pytestmark = reference.gate()
CAP = 6 * MIN_BOND


def apply(k, sides, mids, op):
    kind, i = op
    m = mids[i % len(mids)]
    owner = k.b.ownerOf(m)
    if kind == "top":
        def top(s):
            with boa.env.prank(owner):
                s.bond.topUpBond(m, 2 * MIN_BOND)
        both(sides, top)
    elif kind == "warm":
        both(sides, lambda s: s.bond.warm(m))
    elif kind == "exit":
        def leave(s):
            with boa.env.prank(owner):
                s.bond.requestExit(m)
        both(sides, leave)
    elif kind in ("lock", "unlock"):
        def move(s):
            with boa.env.prank(s.settlement):
                getattr(s.bond, kind)(m, MIN_BOND // 2)
        both(sides, move)
    elif kind == "forfeit":
        def lose(s):
            with boa.env.prank(s.jury.address):
                s.bond.forfeit([m], MIN_BOND // 10, [])
        both(sides, lose)
    elif kind == "wait":
        boa.env.time_travel(seconds=7 * 86400)


def check(v, r, mids):
    got = [drawn(v.bond, m) for m in mids]
    assert got == [r.bond.drawn(m) for m in mids]
    assert all(w == 0 or MIN_BOND <= w <= CAP for w in got)
    return got


ops = st.lists(st.tuples(st.sampled_from(["top", "warm", "exit", "lock", "unlock", "forfeit",
                                          "wait"]),
                         st.integers(0, 29)), max_size=8)


@settings(max_examples=runs(6), deadline=None,
          suppress_health_check=[HealthCheck.too_slow, HealthCheck.data_too_large])
@given(rounds=st.lists(ops, min_size=1, max_size=3))
def test_both_bonds_weigh_count_and_gate_alike(rounds):
    bonds = [MIN_BOND + i * MIN_BOND // 4 for i in range(26)]
    with boa.env.anchor():
        k, v, r, mids = pair(bonds)
        for m in mids:
            owner = k.b.ownerOf(m)
            k.token.mint(owner, 20 * MIN_BOND)
            with boa.env.prank(owner):
                for s in (v, r):
                    k.token.approve(s.bond.address, 10 * MIN_BOND)
        into_fresh_epoch()
        weights = check(v, r, mids)
        assert weights == [min(b, CAP) for b in bonds]
        assert v.jury.drawCount() == r.bond.drawCount() == 26
        assert v.bond.juryReady() and r.bond.juryReady()
        for rnd in rounds:
            for op in rnd:
                apply(k, (v, r), mids, op)
                check(v, r, mids)
            into_fresh_epoch()
            weights = check(v, r, mids)
            count = sum(1 for w in weights if w)
            assert v.jury.drawCount() == r.bond.drawCount() == count
            assert v.bond.drawWeight() == r.bond.drawWeight() == sum(weights)
            assert v.bond.juryReady() == r.bond.juryReady() == (count >= 25)
            assert v.jury.juryReady() == r.jury.juryReady() == (count >= 25)
