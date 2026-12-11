# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The bond slash-share accounting (src/bond_reward.vy) under the rounding
formal/Formal/Nox/Reward.lean proves: in fuzzed runs of joins, top-ups,
slashes, harvests, exits and withdrawals, the pending harvests never exceed
what is set aside, and every token that entered is a bond, a credit, set
aside, carried or burned, to the wei. A model of the round-down rule of the reference
on the same kind of run shows the shortfall this rounding removes."""

import boa
from hypothesis import settings, strategies as st
from hypothesis.stateful import RuleBasedStateMachine, invariant, rule

from conftest import load, runs

WHO = [boa.env.generate_address(f"m{i}") for i in range(5)]
PROVER = boa.env.generate_address("prover")
ACC = 10**18


class Accounting(RuleBasedStateMachine):
    def __init__(self):
        super().__init__()
        self.token = load("token.vy", 0)
        self.h = load("bond_reward_harness.vy", self.token.address)
        self.token.mint(self.h.address, 10**30)
        self.supply = self.token.totalSupply()

    @rule(i=st.integers(0, 4), amount=st.integers(1, 10**6))
    def join(self, i, amount):
        self.h.join(WHO[i], amount)

    @rule(i=st.integers(0, 4))
    def slash(self, i):
        if self.h.machines(WHO[i])[2]:
            self.h.slash(WHO[i], PROVER)

    @rule(i=st.integers(0, 4))
    def leave(self, i):
        if self.h.machines(WHO[i])[2]:
            self.h.leave(WHO[i])

    @rule(i=st.integers(0, 4))
    def harvest(self, i):
        self.h.harvest(WHO[i])

    @rule(i=st.integers(0, 5))
    def withdraw(self, i):
        self.h.withdraw((WHO + [PROVER])[i])

    @invariant()
    def set_aside_covers_every_harvest(self):
        assert sum(self.h.pending(w) for w in WHO) <= self.h.reserved()

    @invariant()
    def every_token_is_accounted_for(self):
        credits = sum(self.h.credit(a) for a in WHO + [PROVER])
        assert self.h.held() == (self.h.totalBonded() + credits + self.h.reserved()
                                 + self.h.undistributed())
        # What no active bond could take is burned, not credited (review T1).
        assert self.token.totalSupply() == self.supply - self.h.burned()


TestAccounting = Accounting.TestCase
TestAccounting.settings = settings(max_examples=runs(60), stateful_step_count=40, deadline=None)


def overdraw(rounding_up, bonds, pots, seed):
    """Distributions over fixed bonds, each machine harvesting at random
    between them; returns what the harvests took beyond what was set aside.
    `rounding_up` False is the rule of the reference (set-aside and debt rounded
    down), True this module."""
    import random
    rnd = random.Random(seed)
    up = (lambda x: -(-x // ACC)) if rounding_up else (lambda x: x // ACC)
    acc = carried = aside_total = taken = 0
    debt = [0] * len(bonds)
    total = sum(bonds)
    for pot in pots:
        p = pot + carried
        per_bond = p * ACC // total
        aside = up(per_bond * total)
        acc, carried, aside_total = acc + per_bond, p - aside, aside_total + aside
        for i, b in enumerate(bonds):
            if rnd.random() < 0.7:
                taken += max(0, b * acc // ACC - debt[i])
                debt[i] = up(b * acc)
    return taken - aside_total


def test_the_reference_rounding_owes_more_than_it_set_aside():
    """A run found by search: the rule of the reference harvests a wei more than
    it set aside; under this module rule the same run stays covered."""
    bonds, pots = [2202, 9326, 1034, 4180, 1932], [32, 49, 29, 31, 42, 25, 14, 7]
    assert overdraw(False, bonds, pots, 1) == 1
    assert overdraw(True, bonds, pots, 1) <= 0
