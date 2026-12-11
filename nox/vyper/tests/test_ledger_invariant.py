# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Stateful fuzzing of the ledger against formal/Formal/Nox/Solvency.lean:
over random sequences of holds, settlements, refunds, withdrawals, pool
claims, rolls and time steps, the token balance always equals credit plus
held plus pooled, the credit total equals the sum of every account
credit, held funds stay under the cap, and the credit of the team only falls
when the team withdraws."""

import boa
from hypothesis import settings, strategies as st
from hypothesis.stateful import RuleBasedStateMachine, invariant, rule

from conftest import CAP_CEILING, CAP_START, EPOCH, YEAR, fund, load, runs

ACTORS = [boa.env.generate_address(f"actor{i}") for i in range(4)]
ZERO = "0x" + "00" * 20
who = st.sampled_from(ACTORS)
maybe = st.sampled_from(ACTORS + [ZERO])
amounts = st.integers(min_value=1, max_value=10**22)


class Ledger(RuleBasedStateMachine):
    def __init__(self):
        super().__init__()
        self.team = boa.env.generate_address("team")
        self.token = load("token.vy", 0)
        self.led = load("ledger_harness.vy", self.token.address, self.team,
                        CAP_START, CAP_CEILING)
        self.team_credit = 0
        self.epochs = 1

    @rule(a=amounts, by=who)
    def hold(self, a, by):
        if self.led.held() + a > self.led.cap():
            return
        fund(self.token, self.led, by, a)
        with boa.env.prank(by):
            self.led.hold(a)

    @rule(frac=st.integers(1, 100), payee=who, creator=maybe, worker=maybe)
    def settle(self, frac, payee, creator, worker):
        a = self.led.held() * frac // 100
        if a:
            self.led.settle(a, payee, creator, worker)

    @rule(frac=st.integers(1, 100), to=who)
    def refund(self, frac, to):
        a = self.led.held() * frac // 100
        if a:
            self.led.refund(to, a)

    @rule(by=st.sampled_from(ACTORS + ["team"]))
    def withdraw(self, by):
        by = self.team if by == "team" else by
        if self.led.credit(by):
            with boa.env.prank(by):
                self.led.withdraw_credit(by)
            if by == self.team:
                self.team_credit = 0

    @rule(pool=st.sampled_from([1, 2]), by=who, back=st.integers(1, 4))
    def claim(self, pool, by, back):
        e = self.led.epoch_now()
        if e >= back and self.led.pool_share(pool, e - back, by):
            with boa.env.prank(by):
                self.led.claim_pool(pool, e - back, by)

    @rule(pool=st.sampled_from([1, 2]), back=st.integers(1, 4))
    def roll(self, pool, back):
        e = self.led.epoch_now()
        if e >= back and self.led.pool_weight(e - back, pool) == 0 \
                and self.led.pool_pot(e - back, pool):
            self.led.roll_pool(pool, e - back)

    @rule(dt=st.sampled_from([1, EPOCH // 2, EPOCH, YEAR]))
    def warp(self, dt):
        boa.env.time_travel(seconds=dt)

    @invariant()
    def conserved(self):
        led = self.led
        assert self.token.balanceOf(led.address) == \
            led.total_credit() + led.held() + led.pooled()
        assert led.total_credit() == sum(led.credit(x) for x in ACTORS + [self.team])
        assert led.held() <= led.cap()

    @invariant()
    def team_only_receives(self):
        c = self.led.credit(self.team)
        assert c >= self.team_credit
        self.team_credit = c


Ledger.TestCase.settings = settings(max_examples=runs(300), stateful_step_count=40, deadline=None)
TestLedger = Ledger.TestCase
