# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The bond, settlement and jury together, as deployed, under
random sequences: purchases paid and escrowed, confirmations and
collections after the window, slashes by equivocation, harvests, top-ups,
exits and withdrawals of bond and of credit, bounties judged by the real
jury with random votes, and time. After every step: no token is created or
lost (the supply of the token is what every holder and contract has), the bond is
solvent, and the settlement holds exactly its credits, held funds and pools.
NOX_DEEP raises the number of sequences (conftest.runs)."""

import boa
from hypothesis import settings, strategies as st
from hypothesis.stateful import RuleBasedStateMachine, invariant, precondition, rule

from bond_kit import MIN_BOND
from conftest import runs
from test_gas_table import bounty_and_jury
from test_nox_access import ESCROWED, PAID, listed, pay, world
from test_nox_deploy import JN, N, op

DEAD = "0x000000000000000000000000000000000000dEaD"

DAY = 86400
PRICE = 7 * 10**18 + 3


class Market(RuleBasedStateMachine):
    def __init__(self):
        super().__init__()
        self.k, self.mids = world()
        self.seller = boa.env.generate_address("inv-seller")
        self.buyer = boa.env.generate_address("inv-buyer")
        self.prover = boa.env.generate_address("inv-prover")
        self.poster = boa.env.generate_address("inv-poster")
        self.paid = listed(self.k, 2, PAID, PRICE, self.seller)
        self.esc = listed(self.k, 3, ESCROWED, PRICE, self.seller, salt=b"\x02" * 32)
        self.orders, self.exiting, self.days, self.bounties = [], set(), 0, 0
        # DEAD receives what a settlement jury fee leaves (review T1b).
        self.people = [self.seller, self.buyer, self.prover, self.poster, DEAD] + \
            [op(self.k, i) for i in range(JN)]

    def _try(self, who, fn, *args):
        """(True, result) when the call is accepted; (False, None) when it is
        refused, which changes nothing, as the invariants check."""
        try:
            with boa.env.prank(who):
                return True, fn(*args)
        except Exception:
            return False, None

    @rule(escrow=st.booleans())
    def buy(self, escrow):
        pay(self.k, self.buyer, self.k.s.address, PRICE)
        if escrow:
            ok, oid = self._try(self.buyer, self.k.s.buyEscrowed, self.esc, PRICE)
            if ok:
                self.orders.append(oid)
        else:
            self._try(self.buyer, self.k.s.buy, self.paid, PRICE)

    @precondition(lambda self: self.orders)
    @rule(i=st.integers(0, 50), collect=st.booleans())
    def close(self, i, collect):
        oid = self.orders.pop(i % len(self.orders))
        if collect:
            self._try(self.seller, self.k.s.collect, oid)
        else:
            self._try(self.buyer, self.k.s.confirm, oid)

    @rule(i=st.integers(4, N - 1))
    def slash(self, i):
        a, sa = self.k.statement(i, body=b"\x01" * 32)
        b, sb = self.k.statement(i, body=b"\x02" * 32)
        self._try(self.prover, self.k.b.proveEquivocation, a, sa, b, sb)

    @rule(i=st.integers(0, N - 1), amount=st.integers(1, 3 * MIN_BOND))
    def top_up(self, i, amount):
        self.k.token.mint(op(self.k, i), amount)
        self._try(op(self.k, i), self.k.token.approve, self.k.b.address, amount)
        self._try(op(self.k, i), self.k.b.topUpBond, self.mids[i], amount)

    @rule(i=st.integers(0, N - 1))
    def harvest(self, i):
        self._try(op(self.k, i), self.k.b.claimRewards, self.mids[i])

    @rule(i=st.integers(6, N - 1))
    def exit(self, i):
        if i in self.exiting:
            self._try(op(self.k, i), self.k.b.withdrawBond, self.mids[i])
        elif self._try(op(self.k, i), self.k.b.requestExit, self.mids[i])[0]:
            self.exiting.add(i)

    @rule(who=st.integers(0, N + 3))
    def withdraw(self, who):
        a = self.people[who % len(self.people)]
        self._try(a, self.k.b.withdrawCredit, a)
        self._try(a, self.k.s.withdraw_credit, a)
        self._try(a, self.k.jury.withdrawCredit, a)

    @precondition(lambda self: self.bounties < 1 and self.days < 100)
    @rule()
    def bounty(self):
        """A whole bounty round on the real jury (machines 0 and 1 claim)."""
        self.bounties += 1
        try:
            bounty_and_jury(lambda who, c, fn, *a: getattr(c, fn)(*a, sender=who),
                            self.k, self.mids, self.poster)
        except Exception:
            pass
        self.days += 5

    @precondition(lambda self: self.days < 140)
    @rule(days=st.integers(0, 25))
    def wait(self, days):
        boa.env.time_travel(seconds=days * DAY)
        self.days += days

    @invariant()
    def no_token_made_or_lost(self):
        k = self.k
        holders = self.people + [self.buyer, k.b.address, k.s.address, k.jury.address,
                                 k.reg.address]
        assert sum(k.token.balanceOf(a) for a in set(map(str, holders))) == k.token.totalSupply()

    @invariant()
    def every_contract_holds_what_it_owes(self):
        k = self.k
        assert k.b.solvent()
        assert k.token.balanceOf(k.s.address) == k.s.total_credit() + k.s.held() + k.s.pooled()


TestMarket = Market.TestCase
TestMarket.settings = settings(max_examples=runs(30), stateful_step_count=25, deadline=None)
