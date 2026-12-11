# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The tree of the jury draw (src/bond_draw.vy) against two plain lists of
weights, the live one and the one as it stood when the epoch began: in
fuzzed runs of additions and removals over slots across the whole tree,
with jumps of one to three epochs, every read (total, prefix, find) is the
that of the epoch-start list, however many writes one node takes inside the epoch,
and the live total is that of the live list. Slots outside the tree, targets not
below the total and values past 2^112 - 1 are refused."""

import boa
from hypothesis import settings, strategies as st
from hypothesis.stateful import RuleBasedStateMachine, invariant, rule

from conftest import load, runs

CAP = 2**20
EPOCH = 7200
SLOTS = [1, 2, 3, 7, 8, 1000, 2**19, CAP - 1, CAP]


class Draw(RuleBasedStateMachine):
    def __init__(self):
        super().__init__()
        self.h = load("bond_draw_harness.vy")
        self.w = {s: 0 for s in SLOTS}
        self.start = dict(self.w)
        boa.env.time_travel(blocks=EPOCH - boa.env.evm.patch.block_number % EPOCH)

    @rule(i=st.integers(0, len(SLOTS) - 1), amount=st.integers(0, 10**20))
    def add(self, i, amount):
        self.h.add(SLOTS[i], amount)
        self.w[SLOTS[i]] += amount

    @rule(i=st.integers(0, len(SLOTS) - 1), frac=st.integers(0, 100))
    def sub(self, i, frac):
        amount = self.w[SLOTS[i]] * frac // 100
        self.h.sub(SLOTS[i], amount)
        self.w[SLOTS[i]] -= amount

    @rule(n=st.integers(1, 3), into=st.integers(0, EPOCH - 1))
    def next_epoch(self, n, into):
        """n epochs on, into blocks past the start of that epoch."""
        b = boa.env.evm.patch.block_number
        boa.env.time_travel(blocks=(b // EPOCH + n) * EPOCH + into - b)
        self.start = dict(self.w)

    @rule(t=st.integers(0, 10**21))
    def find(self, t):
        total = sum(self.start.values())
        if t >= total:
            with boa.reverts("target"):
                self.h.find(t)
            return
        acc = 0
        for s in SLOTS:
            if acc <= t < acc + self.start[s]:
                assert self.h.find(t) == s
                return
            acc += self.start[s]

    @invariant()
    def prefixes_and_total(self):
        assert self.h.drawTotal() == sum(self.start.values())
        assert self.h.liveTotal() == sum(self.w.values())
        for s in SLOTS:
            assert self.h.prefix(s) == sum(v for k, v in self.start.items() if k <= s)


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


def test_many_writes_to_one_node_in_an_epoch_leave_its_reads_at_the_start():
    h = load("bond_draw_harness.vy")
    boa.env.time_travel(blocks=EPOCH - boa.env.evm.patch.block_number % EPOCH)
    h.add(8, 5)
    boa.env.time_travel(blocks=EPOCH)
    assert h.drawTotal() == 5 and h.find(4) == 8
    for k in range(40):
        h.add(8, 3)
        h.sub(8, 1)
        h.add(1, 2)
        assert h.drawTotal() == 5 and h.prefix(8) == 5 and h.find(4) == 8
    assert h.liveTotal() == 5 + 40 * 4
    boa.env.time_travel(blocks=3 * EPOCH)
    assert h.drawTotal() == 165 and h.prefix(1) == 80 and h.prefix(8) == 165


def test_a_value_past_2_112_is_refused():
    h = load("bond_draw_harness.vy")
    h.add(1, 2**112 - 1)
    with boa.reverts("amount"):
        h.add(2, 1)
