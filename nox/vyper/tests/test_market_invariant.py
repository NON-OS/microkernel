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

import os

import boa
from hypothesis import settings, strategies as st
from eth_abi import encode
from eth_hash.auto import keccak
from hypothesis.stateful import invariant, rule

from bond_kit import MIN_BOND
from conftest import Fresh, runs
from swarm_kit import keep_on
from test_gas_table import bounty_and_jury
from test_nox_access import ESCROWED, PAID, TAG_BOUNTY, listed, pay, world
from test_nox_deploy import JN, N, op

DEAD = "0x000000000000000000000000000000000000dEaD"

DAY = 86400
PRICE = 7 * 10**18 + 3


class Market(Fresh):
    def __init__(self):
        super().__init__()
        # Swarm testing switches a random subset of rules off for each case;
        # wait stays on in every case, so each case has a step that advances.
        keep_on(self, "wait")
        self.k, self.mids = world()
        self.seller = boa.env.generate_address("inv-seller")
        self.buyer = boa.env.generate_address("inv-buyer")
        self.prover = boa.env.generate_address("inv-prover")
        self.poster = boa.env.generate_address("inv-poster")
        self.paid = listed(self.k, 2, PAID, PRICE, self.seller)
        self.esc = listed(self.k, 3, ESCROWED, PRICE, self.seller, salt=b"\x02" * 32)
        self.orders, self.exiting, self.days, self.bounties = [], set(), 0, 0
        # paid: orders whose close was accepted; hit and eff count the steps
        # that changed state (an accepted call or time moved), per case.
        self.paid_orders, self.hit, self.eff = [], False, 0
        # DEAD receives what a settlement jury fee leaves (review T1b).
        self.people = [self.seller, self.buyer, self.prover, self.poster, DEAD] + \
            [op(self.k, i) for i in range(JN)]

    def _try(self, who, fn, *args):
        """(True, result) when the call is accepted; (False, None) when it is
        refused, which changes nothing, as the invariants check."""
        try:
            with boa.env.prank(who):
                out = fn(*args)
            self.hit = True
            return True, out
        except boa.BoaError:  # a refusal; any other error fails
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

    @rule(i=st.integers(0, 50), collect=st.booleans())
    def close(self, i, collect):
        """With no open order the buyer confirms a paid order, or one never
        made, and the contract answers with its exact refusal."""
        if not self.orders:
            if self.paid_orders:
                with boa.env.prank(self.buyer), boa.reverts("wrong state"):
                    self.k.s.confirm(self.paid_orders[i % len(self.paid_orders)])
            else:
                with boa.env.prank(self.buyer), boa.reverts("not buyer"):
                    self.k.s.confirm(b"\x00" * 32)
            return
        oid = self.orders.pop(i % len(self.orders))
        if collect:
            ok = self._try(self.seller, self.k.s.collect, oid)[0]
        else:
            ok = self._try(self.buyer, self.k.s.confirm, oid)[0]
        if ok:
            self.paid_orders.append(oid)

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

    @rule()
    def bounty(self):
        """A whole bounty round on the real jury (machines 0 and 1 claim),
        once per case before day 100; after it, machine 0 claims the same
        bounty again and the contract answers with its exact refusal."""
        if self.bounties < 1 and self.days < 100:
            self.bounties += 1
            try:
                bounty_and_jury(lambda who, c, fn, *a: getattr(c, fn)(*a, sender=who),
                                self.k, self.mids, self.poster)
                self.hit = True
            except boa.BoaError:  # a refusal the random state earned; any other error fails
                pass
            self.days += 5
            return
        bid = keccak(encode(["bytes32", "uint256", "address", "address", "uint256"],
                            [TAG_BOUNTY, boa.env.evm.patch.chain_id, self.k.s.address,
                             self.poster, 0]))
        b = self.k.s.bountyOf(bid)
        why = "wrong state" if b.state != 1 else \
            "too late" if boa.env.evm.patch.timestamp >= b.claimEnd else "already claimed"
        st_, sig = self.k.statement(0, kind=4, subject=bid, body=keccak(op(self.k, 0).encode()))
        with boa.env.prank(op(self.k, 0)), boa.reverts(why):
            self.k.s.claimBounty(bid, st_, sig)

    @rule(days=st.integers(0, 25))
    def wait(self, days):
        """Time moves at most to day 140 of the case."""
        days = min(days, max(0, 140 - self.days))
        if days:
            boa.env.time_travel(seconds=days * DAY)
            self.days += days
            self.hit = True

    @invariant()
    def count_effective_step(self):
        """Runs after each step: a step counts when it changed state."""
        self.eff += self.hit
        self.hit = False

    def teardown(self):
        log = os.environ.get("NOX_DEPTH_LOG")
        if log:
            with open(log, "a") as f:
                f.write(f"{self.eff}\n")
        super().teardown()

    @invariant()
    def no_token_made_or_lost(self):
        k = self.k
        holders = self.people + [self.buyer, k.b.address, k.s.address, k.jury.address,
                                 k.reg.address]
        assert sum(k.token.balanceOf(a) for a in sorted(set(map(str, holders)))) == k.token.totalSupply()

    @invariant()
    def every_contract_holds_what_it_owes(self):
        k = self.k
        assert k.b.solvent()
        assert k.token.balanceOf(k.s.address) == k.s.total_credit() + k.s.held() + k.s.pooled()


TestMarket = Market.TestCase
TestMarket.settings = settings(max_examples=runs(30), stateful_step_count=60, deadline=None)
