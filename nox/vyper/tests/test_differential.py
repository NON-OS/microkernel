# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Differential fuzzing of the Vyper NoxWorkSettlement against the Solidity
reference (nox/package), the reference run with its fee fixed at 10%.

Every path is compared except the fee split, which differs by design and is
pinned by formal/Formal/Nox/Fee.lean instead: the reference splits a fee
10% treasury, 20% creators, 70% work; the product 30% team, 20% creators,
50% work. So the team or treasury credit, the work pool and the pooled
total are not compared; everything else is, after every call: which calls
revert, held funds, the credit of every other account, the creator pool and its
weights, listings, orders, locked stake and the token balance less what the
two splits route differently."""

import boa
from boa.contracts.base_evm_contract import BoaError
import pytest
from hypothesis import event, settings, strategies as st
from hypothesis.stateful import RuleBasedStateMachine, invariant, precondition, rule

import reference
from eth_account import Account

from conftest import load
from market import Operator
from vouchers import sign, voucher

pytestmark = pytest.mark.skipif(not reference.available(),
                                reason="build nox/package first: forge build --no-lint")
PAID, ESCROWED = 1, 3
ACTORS = [boa.env.generate_address(f"diff{i}") for i in range(3)]
PAYOUT = boa.env.generate_address("diffpayout")
who = st.sampled_from(ACTORS)
DAY = 86400
PAYER = Account.from_key(b"\x33" * 32)
NONE = b"\x00" * 32


def both(name, calls):
    """Runs one call on each side; both must revert or both succeed."""
    out = []
    for c in calls:
        try:
            out.append(("ok", c()))
        except BoaError:  # an EVM revert; any other error fails the test
            out.append(("revert", None))
    assert out[0][0] == out[1][0], f"{name}: vyper {out[0][0]}, reference {out[1][0]}"
    event(f"{name} {out[0][0]}")
    return out


class Pair(RuleBasedStateMachine):
    def __init__(self):
        super().__init__()
        self.token = load("token.vy", 0)
        self.team = boa.env.generate_address("diffteam")
        self.v, self.r = reference.build_pair(self.token, self.team)
        self.op = Operator(self.v, "diffop")
        self.r.bond.enrol(self.op.machine, self.op.address, self.v.bond.machineOf(self.op.machine)[8],
                          self.v.bond.machineOf(self.op.machine)[9])
        self.listings = []
        self.orders = []
        self.channels = []

    def _pay(self, side, buyer, amount):
        self.token.mint(buyer, amount)
        with boa.env.prank(buyer):
            self.token.approve(side.s.address, amount)

    @rule(model=st.sampled_from([PAID, ESCROWED]), price=st.integers(0, 10**21),
          salt=st.integers(0, 3))
    def list(self, model, price, salt):
        lst = self.op.listing(model, price, PAYOUT, salt=bytes([salt]) * 32)
        res = both("list", [lambda: self.op.list(self.v, lst), lambda: self.op.list(self.r, lst)])
        if res[0][0] == "ok":
            self.listings.append((res[0][1], res[1][1], model, price))

    @precondition(lambda self: self.listings)
    @rule(i=st.integers(0, 50), buyer=who, slack=st.integers(-1, 1), escrow=st.booleans())
    def buy(self, i, buyer, slack, escrow):
        lv, lr, _, price = self.listings[i % len(self.listings)]
        cap = max(price + slack, 0)
        calls = []
        for side, lid in ((self.v, lv), (self.r, lr)):
            self._pay(side, buyer, price)
            fn = side.s.buyEscrowed if escrow else side.s.buy
            calls.append(lambda fn=fn, lid=lid: _as(buyer, lambda: fn(lid, cap)))
        res = both("buyEscrowed" if escrow else "buy", calls)
        if res[0][0] == "ok" and escrow:
            self.orders.append((res[0][1], res[1][1], buyer))

    @precondition(lambda self: self.orders)
    @rule(i=st.integers(0, 50), own=st.booleans(), other=who)
    def confirm(self, i, own, other):
        ov, orf, buyer = self.orders[i % len(self.orders)]
        by = buyer if own else other
        both("confirm", [lambda: _as(by, lambda: self.v.s.confirm(ov)),
              lambda: _as(by, lambda: self.r.s.confirm(orf))])

    @precondition(lambda self: self.orders)
    @rule(i=st.integers(0, 50))
    def collect(self, i):
        ov, orf, _ = self.orders[i % len(self.orders)]
        both("collect", [lambda: self.v.s.collect(ov), lambda: self.r.s.collect(orf)])

    @precondition(lambda self: self.listings)
    @rule(i=st.integers(0, 50), own=st.booleans())
    def delist(self, i, own):
        lv, lr, _, _ = self.listings[i % len(self.listings)]
        by = self.op.address if own else ACTORS[0]
        both("delist", [lambda: _as(by, lambda: self.v.s.delist(lv)),
              lambda: _as(by, lambda: self.r.s.delist(lr))])

    @rule()
    def withdraw(self):
        both("withdraw", [lambda: _as(PAYOUT, lambda: self.v.s.withdraw_credit(PAYOUT)),
              lambda: _as(PAYOUT, lambda: self.r.s.withdrawCredit(PAYOUT))])

    @rule(amount=st.integers(0, 10**21), days=st.integers(0, 4))
    def open(self, amount, days):
        expiry = boa.env.evm.patch.timestamp + days * DAY
        calls = []
        for side in (self.v, self.r):
            self._pay(side, PAYER.address, amount)
            calls.append(lambda side=side: _as(PAYER.address, lambda: side.s.open(
                PAYOUT, NONE, amount, expiry, PAYER.address)))
        res = both("open", calls)
        if res[0][0] == "ok":
            self.channels.append((res[0][1], res[1][1], expiry, amount))

    @precondition(lambda self: self.channels)
    @rule(i=st.integers(0, 50), frac=st.integers(0, 110))
    def drain(self, i, frac):
        cv, cr, expiry, amount = self.channels[i % len(self.channels)]
        cum = amount * frac // 100
        calls = []
        for side, cid in ((self.v, cv), (self.r, cr)):
            vo = voucher(cid, PAYER.address, PAYOUT, NONE, cum, expiry)
            calls.append(lambda side=side, vo=vo: side.s.settle(
                [vo], [sign(PAYER.key, side.s.address, vo)]))
        both("settle voucher", calls)

    @precondition(lambda self: self.channels)
    @rule(i=st.integers(0, 50))
    def close(self, i):
        cv, cr, _, _ = self.channels[i % len(self.channels)]
        both("close", [lambda: self.v.s.close(cv), lambda: self.r.s.close(cr)])

    @rule(dt=st.sampled_from([1, DAY, 3 * DAY, 7 * DAY]))
    def warp(self, dt):
        boa.env.time_travel(seconds=dt)

    @invariant()
    def same_state(self):
        v, r = self.v.s, self.r.s
        assert v.held() == r.held()
        for a in ACTORS + [PAYOUT, PAYER.address]:
            assert v.credit(a) == r.credit(a)
        e = v.epoch_now()
        assert e == r.epochNow()
        for k in range(max(0, e - 2), e + 1):
            assert v.pool_pot(k, 2) == r.poolPot(k, 2)
            assert v.weight_of(k, 2, PAYOUT) == r.weightOf(k, 2, PAYOUT)
        for lv, lr, _, _ in self.listings:
            assert tuple(v.listingOf(lv)) == tuple(r.listingOf(lr))
        for ov, orf, _ in self.orders:
            a, b = v.orderOf(ov), r.orderOf(orf)
            assert tuple(a)[1:] == tuple(b)[1:]
        for cv, cr, _, _ in self.channels:
            assert tuple(v.channelOf(cv))[1:] == tuple(r.channelOf(cr))[1:]
        assert self.v.bond.machineOf(self.op.machine)[10] == self.r.bond.machineOf(self.op.machine)[10]
        # The token balance less what the two splits route differently.
        assert self.token.balanceOf(v.address) - v.credit(self.team) - v.pooled() == \
            self.token.balanceOf(r.address) - r.credit(self.team) - r.pooled()


def _as(sender, fn):
    with boa.env.prank(sender):
        return fn()


Pair.TestCase.settings = settings(max_examples=200, stateful_step_count=30, deadline=None)
TestDifferential = Pair.TestCase
