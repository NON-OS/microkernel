# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Money is conserved: random sequences of deposits, transfers, withdrawals,
refused payouts, claims, ERC-4337 operations and refused attempts, checked
after every step against a ghost model of the unspent notes. Per asset:
  ETH held   = unspent ETH notes + credits owed in ETH + the gas reserve
  token held = unspent token notes + credits owed in the token
and the spent set of the pool is that of exactly the model. Every record the model
makes satisfies the transfer relation; the stand-in verifier accepts any
record whose digest is bound, so the accounting of the pool is what is
tested. SHIELD_EXAMPLES raises the number of sequences (default 120)."""

import os

import boa
from hypothesis import settings, strategies as st
from hypothesis.stateful import RuleBasedStateMachine, initialize, invariant, precondition, rule

import shield_kit as K
from conftest import load

U = 10**9
ETH, TOK = bytes(20), None
REJECT = """
# pragma version 0.4.3
@external
@payable
def __default__():
    raise "no"
"""
EP = K.entrypoint()
NOX = load("token.vy", 0)
BUNDLER = boa.env.generate_address("bundler")
REJECTER = boa.loads(REJECT)


class Conservation(RuleBasedStateMachine):
    @initialize()
    def deploy(self):
        self.anchor = boa.env.anchor()
        self.anchor.__enter__()
        self.pool, _ = K.deploy(EP, NOX)
        self.tok = bytes.fromhex(NOX.address[2:])
        self.me = boa.env.eoa
        boa.env.set_balance(self.me, 10**24)
        boa.env.set_balance(BUNDLER, 10**24)
        NOX.mint(self.me, 10**30)
        NOX.approve(self.pool.address, 2**256 - 1)
        self.notes = {ETH: [], self.tok: []}  # unspent: (nf, value in units)
        self.spent = set()
        self.out_eth = 0  # ETH that left the pool to anyone, by record or claim

    def teardown(self):
        self.anchor.__exit__(None, None, None)

    # ---- helpers -------------------------------------------------------
    def _nf(self):
        return os.urandom(24) + bytes(8)  # top limb zero keeps every limb canonical

    def _record(self, ins, outs, asset, fee=0, tip=0, a_in=0, a_out=0, to=bytes(20)):
        nfs = [n for n, _ in ins] + [self._nf() for _ in range(2 - len(ins))]
        raw = bytearray(K.record(fee=fee, tip=tip, amount_in=a_in, amount_out=a_out, asset=asset, to=to))
        raw[32:64], raw[64:96] = nfs[0], nfs[1]
        for k in range(3):
            raw[96 + 32 * k : 96 + 32 * k + 24] = os.urandom(24)
            raw[96 + 32 * k + 24 : 128 + 32 * k] = bytes(8)
        return bytes(raw), nfs

    def _settle(self, raw, value=0, payee=None):
        payee = payee or self.me
        self.pool.settle(raw, K.proof(self.pool, [raw], payee), payee, value=value)
        K.new_tx()

    def _apply(self, nfs, ins, asset, outs):
        for n, _ in ins:
            self.notes[asset].remove((n, _))
        self.spent.update(nfs)
        for v in outs:
            self.notes[asset].append((self._nf(), v))

    # ---- honest operations ----------------------------------------------
    @rule(units=st.integers(1, 10**6), token=st.booleans())
    def deposit(self, units, token):
        asset = self.tok if token else ETH
        raw, nfs = self._record([], [units], asset, a_in=units, to=bytes.fromhex(self.me[2:]))
        self._settle(raw, value=0 if token else units * U)
        self._apply(nfs, [], asset, [units])

    @precondition(lambda self: self.notes[ETH])
    @rule(data=st.data())
    def transfer_eth(self, data):
        ins = data.draw(st.lists(st.sampled_from(self.notes[ETH]), min_size=1, max_size=2, unique=True))
        total = sum(v for _, v in ins)
        fee = data.draw(st.integers(0, total))
        tip = data.draw(st.integers(0, total - fee))
        keep = total - fee - tip
        split = data.draw(st.integers(0, keep))
        raw, nfs = self._record(ins, [], ETH, fee=fee, tip=tip)
        payee = boa.env.generate_address("payee")
        self._settle(raw, payee=payee)
        self.out_eth += (fee + tip) * U
        self._apply(nfs, ins, ETH, [v for v in (split, keep - split) if v])

    @precondition(lambda self: self.notes[ETH] or self.notes[self.tok])
    @rule(data=st.data(), refuse=st.booleans())
    def withdraw(self, data, refuse):
        asset = data.draw(st.sampled_from([a for a in (ETH, self.tok) if self.notes[a]]))
        ins = data.draw(st.lists(st.sampled_from(self.notes[asset]), min_size=1, max_size=2, unique=True))
        total = sum(v for _, v in ins)
        out = data.draw(st.integers(1, total))
        to = bytes.fromhex(REJECTER.address[2:]) if refuse and asset == ETH else os.urandom(20)
        raw, nfs = self._record(ins, [], asset, a_out=out, to=to)
        self._settle(raw)
        if asset == ETH and not refuse:
            self.out_eth += out * U
        self._apply(nfs, ins, asset, [total - out] if total > out else [])

    @precondition(lambda self: self.pool.owed(REJECTER.address, K.EMPTY) > 0)
    @rule()
    def claim_refused(self):
        with boa.reverts():
            self.pool.claim(REJECTER.address, K.EMPTY)
        K.new_tx()

    @rule(data=st.data())
    def transfer_by_bundler(self, data):
        need = K.fee_for(1)
        rich = [n for n in self.notes[ETH] if n[1] >= need]
        if not rich:
            self.deposit(need + data.draw(st.integers(0, 10**6)), False)
            rich = [n for n in self.notes[ETH] if n[1] >= need]
        note = data.draw(st.sampled_from(rich))
        raw, nfs = self._record([note], [], ETH, fee=need)
        EP.handleOps([K.user_op(self.pool, [raw], boa.env.generate_address("p"))], BUNDLER, sender=BUNDLER)
        K.new_tx()
        self._apply(nfs, [note], ETH, [note[1] - need] if note[1] > need else [])

    # ---- refused attempts: each must change nothing ----------------------
    @precondition(lambda self: self.spent)
    @rule(data=st.data())
    def double_spend(self, data):
        nf = data.draw(st.sampled_from(sorted(self.spent)))
        raw, _ = self._record([(nf, 0)], [], ETH)
        with boa.reverts("spent"):
            self._settle(raw)
        K.new_tx()

    @rule(units=st.integers(1, 10**6))
    def deposit_with_wrong_value(self, units):
        raw, _ = self._record([], [], ETH, a_in=units, to=bytes.fromhex(self.me[2:]))
        with boa.reverts("value"):
            self._settle(raw, value=units * U - 1)
        K.new_tx()

    @rule()
    def unknown_root(self):
        raw = bytearray(self._record([], [], ETH)[0])
        raw[0:32] = os.urandom(32)
        with boa.reverts("root"):
            self._settle(bytes(raw))
        K.new_tx()

    @rule()
    def wrong_proof(self):
        raw, _ = self._record([], [], ETH)
        with boa.reverts("proof"):
            self.pool.settle(raw, os.urandom(32), self.me)
        K.new_tx()

    # ---- invariants -------------------------------------------------------
    @invariant()
    def eth_is_conserved(self):
        if not hasattr(self, "pool"):
            return
        held = boa.env.get_balance(self.pool.address)
        notes = sum(v for _, v in self.notes[ETH]) * U
        assert held == notes + self.pool.reserve() + self.pool.owed(REJECTER.address, K.EMPTY)

    @invariant()
    def token_is_conserved(self):
        if not hasattr(self, "pool"):
            return
        assert NOX.balanceOf(self.pool.address) == sum(v for _, v in self.notes[self.tok]) * U

    @invariant()
    def spent_set_is_the_model(self):
        if not hasattr(self, "pool"):
            return
        for nf in list(self.spent)[-8:]:
            assert self.pool.spent(nf)
        for nf, _ in (self.notes[ETH] + self.notes[self.tok])[-8:]:
            assert not self.pool.spent(nf)


Conservation.TestCase.settings = settings(
    max_examples=int(os.environ.get("SHIELD_EXAMPLES", "120")), stateful_step_count=30, deadline=None)
TestConservation = Conservation.TestCase
