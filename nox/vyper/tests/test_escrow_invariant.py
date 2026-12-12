# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxChunkEscrow and its deposit addresses under random sequences of every
call: fund, fundFrom, deposits to deposit addresses, deliver, disputes of
good and bad chunks, release, refund, withdrawals, pool claims and rolls,
and time. After every step the results of the Lean model hold on the contract:

- held_exact (EscrowRun.lean): held is exactly the open orders' amounts
  (Funded, Delivered and Disputed);
- esc_solvent: the balance is exactly the credits, held and pooled, and the
  credit of every account the run touched sums to the total;
- settles_once: a released or refunded order never changes again;
- refund_whole: a refund credits refundTo the whole amount (and what was
  swept), with no fee and the pools unchanged;
- fwd_own, fundFrom_exact (Forwarder.lean): a call on one order moves no
  other order deposit balance, and fundFrom takes exactly the amount;
- no token is made or lost.
NOX_DEEP raises the number of sequences (conftest.runs)."""

import boa
import pytest
from eth_utils import keccak
from hypothesis import event, settings, strategies as st
from hypothesis.stateful import invariant, precondition, rule

import escrow_kit as ek
from conftest import EPOCH, Fresh, load, runs

# boa casts each deposit clone to the source of the forwarder and warns that the
# the 45 bytes of the clone are not the code of the forwarder, which they are not meant to be.
pytestmark = pytest.mark.filterwarnings("ignore:casted bytecode does not match")
N = 4
OPEN = (1, 2, 3)
SALT = b"\x05" * 32


class Escrow(Fresh):
    def __init__(self):
        super().__init__()
        self.token = load("token.vy", 0)
        self.team = boa.env.generate_address("inv-team")
        self.e, self.fwd = ek.deploy(self.token, self.team)
        self.payee = boa.env.generate_address("inv-payee")
        self.buyer = boa.env.generate_address("inv-buyer")
        self.refund_to = [boa.env.generate_address(f"inv-refund{k}") for k in range(N)]
        self.made = 0
        good = ek.Package(b"package" * 400, keccak(b"good"))
        bad = ek.Package(b"package" * 400, keccak(b"bad"))
        forged = bytearray(bad.plain[1])
        forged[3] ^= 1
        bad.cipher[1] = ek.xor_chunk(bad.key, 1, bytes(forged))
        bad.cipher_leaves = [ek.leaf(1, i, keccak(c)) for i, c in enumerate(bad.cipher)]
        bad.cipher_root = ek.root(bad.cipher_leaves)
        self.good, self.bad = good, bad
        self.pkgs, self.terms, self.ids, self.deps = [], [], [], []
        for k in range(N):
            self.new_order(k % 2 == 1, k + 2)
        self.people = [self.payee, self.buyer, self.team] + self.refund_to
        self.closed = {}
        self.days = 0

    @precondition(lambda self: len(self.ids) < 12)
    @rule(bad=st.booleans(), days=st.integers(1, 7))
    def new_order(self, bad, days):
        """The terms of a fresh order, to be funded with a deadline `days` away."""
        k, self.made = self.made, self.made + 1
        pkg = self.bad if bad else self.good
        t = ek.terms(pkg, self.payee, self.token.address, 10**18 * (k % 5 + 1) + k,
                     ek.now() + days * ek.DAY, self.refund_to[k % N], SALT,
                     salt=k.to_bytes(32, "big"))
        oid = ek.order_id(self.e.address, t)
        self.pkgs.append(pkg)
        self.terms.append(t)
        self.ids.append(oid)
        self.deps.append(self.e.depositAddress(oid))

    def _try(self, who, fn, *args):
        try:
            with boa.env.prank(who):
                return True, fn(*args)
        except boa.BoaError:  # a refusal; any other error fails
            return False, None

    def _deposits(self):
        return [self.token.balanceOf(d) for d in self.deps]

    def _others_kept(self, k, before):
        after = self._deposits()
        assert all(a == b for j, (a, b) in enumerate(zip(after, before)) if j != k), "fwd_own"
        return after

    @rule(k=st.integers(0, 63), via_deposit=st.booleans(),
          then=st.sampled_from(["stay", "deliver", "dispute", "release", "lapse"]))
    def fund(self, k, via_deposit, then):
        k %= len(self.ids)
        t = self.terms[k]
        before = self._deposits()
        if via_deposit:
            self.token.mint(self.deps[k], t[5])
            before = self._deposits()
            ok, _ = self._try(self.buyer, self.e.fundFrom, t, t[5])
            after = self._others_kept(k, before)
            if ok:
                event("fundFrom")
                assert before[k] - after[k] == t[5], "fundFrom_exact"
        else:
            self.token.mint(self.buyer, t[5])
            self._try(self.buyer, self.token.approve, self.e.address, t[5])
            if self._try(self.buyer, self.e.fund, t)[0]:
                event("fund")
            self._others_kept(k, before)
        if then != "stay" and then != "lapse":
            self.deliver(k)
        if then == "dispute":
            self.dispute(k, 1)
        if then in ("dispute", "lapse"):
            if then == "lapse":
                boa.env.time_travel(seconds=8 * ek.DAY)
            self.refund(k)
        if then == "release":
            boa.env.time_travel(seconds=ek.DISPUTE_WINDOW + 1)
            self.release(k)

    @rule(k=st.integers(0, 63), amount=st.integers(1, 10**18))
    def deposit(self, k, amount):
        k %= len(self.ids)
        before = self._deposits()
        self.token.mint(self.deps[k], amount)
        self._others_kept(k, before)

    @rule(k=st.integers(0, 63))
    def deliver(self, k):
        k %= len(self.ids)
        before = self._deposits()
        if self._try(self.payee, self.e.deliver, self.terms[k], self.pkgs[k].key)[0]:
            event("deliver")
        self._others_kept(k, before)

    @rule(k=st.integers(0, 63), i=st.sampled_from([1, 1, 0, 2]))
    def dispute(self, k, i):
        k %= len(self.ids)
        ok, _ = self._try(self.buyer, self.e.dispute, self.terms[k], *self.pkgs[k].dispute(i))
        if ok:
            event("dispute")
            assert self.pkgs[k] is self.bad and i == 1, "only the bad chunk is disputed"

    @rule(k=st.integers(0, 63))
    def release(self, k):
        k %= len(self.ids)
        pooled, team = self.e.pooled(), self.e.credit(self.team)
        amount = self.e.orderOf(self.ids[k])[1]
        ok, _ = self._try(self.buyer, self.e.release, self.terms[k])
        if ok:
            event("release")
            fee = amount // 10
            assert self.e.credit(self.team) - team == fee * 3 // 10
            assert self.e.pooled() - pooled == fee - fee * 3 // 10

    @rule(k=st.integers(0, 63))
    def refund(self, k):
        k %= len(self.ids)
        oid, to = self.ids[k], self.refund_to[k % N]
        state, amount = self.e.orderOf(oid)[:2]
        credit, pooled, team = self.e.credit(to), self.e.pooled(), self.e.credit(self.team)
        before = self._deposits()
        ok, _ = self._try(self.buyer, self.e.refund, self.terms[k], to, SALT)
        after = self._others_kept(k, before)
        if ok:
            event(f"refund from state {state}")
            paid = amount if state in (1, 3) else 0
            assert self.e.credit(to) - credit == paid + before[k], "refund_whole"
            assert after[k] == 0
            assert self.e.pooled() == pooled and self.e.credit(self.team) == team

    @rule(who=st.integers(0, N + 2))
    def withdraw(self, who):
        a = self.people[who]
        self._try(a, self.e.withdrawCredit, a)

    @rule(pool=st.sampled_from([1, 2]), back=st.integers(1, 3))
    def pools(self, pool, back):
        epoch = self.e.epoch_now() - back
        if epoch >= 0:
            self._try(self.payee, self.e.claim_pool, pool, epoch, self.payee)
            self._try(self.buyer, self.e.roll_pool, pool, epoch)

    @precondition(lambda self: self.days < 40)
    @rule(seconds=st.sampled_from([3600, ek.DAY, ek.DISPUTE_WINDOW + 1, EPOCH]))
    def wait(self, seconds):
        boa.env.time_travel(seconds=seconds)
        self.days += seconds // ek.DAY

    @invariant()
    def held_exact(self):
        open_sum = sum(o[1] for o in map(self.e.orderOf, self.ids) if o[0] in OPEN)
        assert self.e.held() == open_sum

    @invariant()
    def esc_solvent(self):
        e = self.e
        assert self.token.balanceOf(e.address) == e.total_credit() + e.held() + e.pooled()
        assert sum(e.credit(a) for a in self.people) == e.total_credit()

    @invariant()
    def settles_once(self):
        for oid in self.ids:
            o = tuple(self.e.orderOf(oid))
            if oid in self.closed:
                assert o == self.closed[oid]
            elif o[0] in (4, 5):
                self.closed[oid] = o

    @invariant()
    def no_token_made_or_lost(self):
        holders = set(map(str, self.people + self.deps + [self.e.address]))
        assert sum(self.token.balanceOf(a) for a in holders) == self.token.totalSupply()


TestEscrow = Escrow.TestCase
TestEscrow.settings = settings(max_examples=runs(30), stateful_step_count=30, deadline=None)
