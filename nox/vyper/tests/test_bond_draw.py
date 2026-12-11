# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The tree of the jury draw (src/bond_draw.vy) against a plain list of weights:
in fuzzed runs of additions and removals over slots across the whole tree,
every prefix is that of the list, and every target finds the slot whose
cumulative range holds it; slots outside the tree and targets not below
the total are refused."""

import boa
from hypothesis import settings, strategies as st
from hypothesis.stateful import RuleBasedStateMachine, invariant, rule

from conftest import load, runs

CAP = 2**20
SLOTS = [1, 2, 3, 7, 8, 1000, 2**19, CAP - 1, CAP]


class Draw(RuleBasedStateMachine):
    def __init__(self):
        super().__init__()
        self.h = load("bond_draw_harness.vy")
        self.w = {s: 0 for s in SLOTS}

    @rule(i=st.integers(0, len(SLOTS) - 1), amount=st.integers(0, 10**20))
    def add(self, i, amount):
        self.h.add(SLOTS[i], amount)
        self.w[SLOTS[i]] += amount

    @rule(i=st.integers(0, len(SLOTS) - 1), frac=st.integers(0, 100))
    def sub(self, i, frac):
        amount = self.w[SLOTS[i]] * frac // 100
        self.h.sub(SLOTS[i], amount)
        self.w[SLOTS[i]] -= amount

    @rule(t=st.integers(0, 10**21))
    def find(self, t):
        total = sum(self.w.values())
        if t >= total:
            with boa.reverts("target"):
                self.h.find(t)
            return
        acc = 0
        for s in SLOTS:
            if acc <= t < acc + self.w[s]:
                assert self.h.find(t) == s
                return
            acc += self.w[s]

    @invariant()
    def prefixes_and_total(self):
        assert self.h.drawTotal() == sum(self.w.values())
        for s in SLOTS:
            assert self.h.prefix(s) == sum(v for k, v in self.w.items() if k <= s)


TestDraw = Draw.TestCase
TestDraw.settings = settings(max_examples=runs(40), stateful_step_count=30, deadline=None)


def test_slots_outside_the_tree_are_refused():
    h = load("bond_draw_harness.vy")
    for bad in (0, CAP + 1):
        with boa.reverts("slot"):
            h.add(bad, 1)
        with boa.reverts("slot"):
            h.prefix(bad)
    with boa.reverts("target"):
        h.find(0)
