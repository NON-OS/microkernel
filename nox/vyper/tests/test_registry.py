# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxReleaseRegistry against the reference forge-built registry, each
over its own bond and a jury stand-in that delivers the verdicts the run
chooses. In fuzzed runs of anchors, attestations, lock releases,
challenges, verdicts and withdrawals, the two accept and refuse the same
calls and agree on every credit, on what is held, on the state of each claim and
attesters, on every machine bond and lock, and on which releases are
reproduced; the registry token balance is always what it holds plus what
it owes, to the wei. Two differences are deliberate (review R1):
the Vyper registry burns the fee of a failed jury, where the reference
credits it back, and keeps a claim counted while a challenge of it is
open if it counted before; and it burns the remainder of every split,
which the reference credits its treasury (review T1). The Vyper registry has no fee setter, pause or
guardian; the reference are never called."""

import os

import boa
import pytest
from eth_abi import encode
from eth_hash.auto import keccak
from hypothesis import settings, strategies as st
from hypothesis.stateful import RuleBasedStateMachine, invariant, rule

from conftest import SRC, load, runs
from market import next_address
from reference import _deploy_artifact, gate

REF = os.path.join(os.path.dirname(__file__), "..", "..", "package", "contracts", "out",
                   "NoxReleaseRegistry.sol", "NoxReleaseRegistry.json")
FEE, STAKE, SEAT, WEEK = 10**17, 10**18, 10**16, 7 * 86400
PEOPLE = [boa.env.generate_address(f"p{i}") for i in range(4)]
TREASURY = boa.env.generate_address("treasury")
MACHINES = [bytes([i + 1]) * 32 for i in range(6)]
SOURCES = [bytes([0x40 + i]) * 32 for i in range(2)]
DIGESTS = [bytes([0x80 + i]) * 32 for i in range(2)]


class World:
    def __init__(self, reference):
        self.token = load("token.vy", 0)
        eoa = str(boa.env.eoa)
        self.bond = load("bond.vy", eoa, SEAT)
        self.jury = load("jury_stub.vy")
        self.bond.pair_jury(self.jury.address, self.token.address)
        planned = next_address(eoa, 0)
        self.bond.set_client(planned, True)
        if reference:
            types = ["address"] * 6 + ["uint256", "uint256"]
            self.r = _deploy_artifact(REF, types, [self.token.address, self.bond.address,
                                      self.jury.address, TREASURY, eoa, eoa, FEE, STAKE],
                                      "NoxReleaseRegistry")
        else:
            self.r = boa.load(os.path.join(SRC, "NoxReleaseRegistry.vy"), self.bond.address,
                              self.jury.address, FEE, STAKE)
        assert self.r.address == planned
        for i, m in enumerate(MACHINES):
            self.bond.enrol(m, PEOPLE[i % 4], b"\x00" * 32, 10 * SEAT)
        for p in PEOPLE:
            self.token.mint(p, 10**21)
            with boa.env.prank(p):
                self.token.approve(self.r.address, 10**21)
        self.anchors = []
        self.juries = []

    def call(self, who, fn, *args):
        try:
            with boa.env.prank(who):
                return True, getattr(self.r, fn)(*args)
        except boa.BoaError:
            return False, None


def both(worlds, f):
    out = [f(w) for w in worlds]
    assert out[0][0] == out[1][0], out
    return out


class Registry(RuleBasedStateMachine):
    def __init__(self):
        super().__init__()
        self.w = [World(False), World(True)]
        # What the Vyper registry burned, by the account the reference
        # credits instead: the fee of a failed jury, by challenger (review
        # R1), and the remainder of every split, under TREASURY (review T1).
        self.burned = {}

    @rule(p=st.integers(0, 3), s=st.integers(0, 1), d=st.integers(0, 1))
    def publish(self, p, s, d):
        out = both(self.w, lambda w: w.call(PEOPLE[p], "publish", SOURCES[s], b"\x01" * 32, DIGESTS[d]))
        if out[0][0]:
            for w, (_, aid) in zip(self.w, out):
                w.anchors.append(aid)

    @rule(a=st.integers(0, 7), m=st.integers(0, 5), d=st.integers(0, 1), op=st.integers(0, 4))
    def attest(self, a, m, d, op):
        def f(w):
            aid = w.anchors[a % len(w.anchors)] if w.anchors else b"\x09" * 32
            return w.call(PEOPLE[op % 4], "attest", aid, MACHINES[m], DIGESTS[d])
        both(self.w, f)

    @rule(a=st.integers(0, 7), m=st.integers(0, 5))
    def release(self, a, m):
        def f(w):
            aid = w.anchors[a % len(w.anchors)] if w.anchors else b"\x09" * 32
            return w.call(PEOPLE[0], "releaseLock", aid, MACHINES[m])
        both(self.w, f)

    @rule(a=st.integers(0, 7), d=st.integers(0, 1), p=st.integers(0, 3))
    def challenge(self, a, d, p):
        def f(w):
            aid = w.anchors[a % len(w.anchors)] if w.anchors else b"\x09" * 32
            return w.call(PEOPLE[p], "challenge", aid, DIGESTS[d])
        for w, (ok, jid) in zip(self.w, both(self.w, f)):
            if ok:
                w.juries.append(jid)

    @rule(j=st.integers(0, 7), outcome=st.integers(0, 3), failed=st.booleans(),
          n=st.integers(0, 5))
    def verdict(self, j, outcome, failed, n):
        if not self.w[0].juries:
            return
        k = j % len(self.w[0].juries)
        v = self.w[0]
        claim = v.r.claimOf(v.r.claimOfJury(v.juries[k]))
        supply = v.token.totalSupply()
        for w in self.w:
            jid = w.juries.pop(k)
            w.jury.deliver(jid, outcome, failed, PEOPLE[:n % 5])
        fee = claim[4] if failed else 0
        if failed:
            self.burned[claim[3]] = self.burned.get(claim[3], 0) + fee
        rest = supply - v.token.totalSupply() - fee
        self.burned[TREASURY] = self.burned.get(TREASURY, 0) + rest

    @rule(days=st.integers(0, 9))
    def wait(self, days):
        boa.env.time_travel(seconds=days * 86400)

    @rule(p=st.integers(0, 3))
    def withdraw(self, p):
        # The Vyper registry credits no treasury (review T1), so only the
        # people withdraw; the reference treasury credit is compared below.
        who = PEOPLE[p]
        if both(self.w, lambda w: w.call(who, "withdrawCredit", who))[0][0]:
            self.burned[who] = 0

    @invariant()
    def the_two_agree_and_hold_what_they_owe(self):
        v, r = self.w
        for who in PEOPLE + [TREASURY]:
            assert v.r.credit(who) + self.burned.get(who, 0) == r.r.credit(who)
        assert v.r.held() == r.r.held()
        assert v.r.totalCredit() + sum(self.burned.values()) == r.r.totalCredit()
        for w in self.w:
            assert w.token.balanceOf(w.r.address) == w.r.held() + w.r.totalCredit()
        for m in MACHINES:
            assert v.bond.machineOf(m)[9:11] == r.bond.machineOf(m)[9:11]
        for va, ra in zip(v.anchors, r.anchors):
            for d in DIGESTS:
                claim = v.r.claimOf(keccak(encode(["bytes32", "bytes32"], [va, d])))
                if claim[2] == 2 and claim[8]:
                    # Challenged after it counted: it keeps counting until
                    # refuted (review R1); the reference stops counting it.
                    assert v.r.reproduced(va, d)
                    continue
                assert v.r.reproduced(va, d) == r.r.reproduced(ra, d)


# Differential against the forge build of the reference (reference.gate: a skip
# with the build command locally, a failure in CI).
TestRegistry = gate(REF)(Registry.TestCase)
TestRegistry.settings = settings(max_examples=runs(40), stateful_step_count=30, deadline=None)


def test_constants_fixed_and_no_setter():
    w = World(False)
    assert (w.r.juryFee(), w.r.stake()) == (FEE, STAKE)
    assert not hasattr(w.r, "setFees") and not hasattr(w.r, "pause")


def anchored(w, d=0):
    with boa.env.prank(PEOPLE[0]):
        aid = w.r.publish(SOURCES[d], b"\x01" * 32, DIGESTS[d])
    for m in range(3):
        with boa.env.prank(PEOPLE[m % 4]):
            w.r.attest(aid, MACHINES[m], DIGESTS[d])
    return aid


def test_a_release_counts_after_quorum_and_window_and_locks_then_release():
    w = World(False)
    aid = anchored(w)
    assert not w.r.reproduced(aid, DIGESTS[0])
    assert w.bond.machineOf(MACHINES[0])[10] == SEAT
    boa.env.time_travel(seconds=WEEK)
    assert w.r.reproduced(aid, DIGESTS[0])
    w.r.releaseLock(aid, MACHINES[0])
    assert w.bond.machineOf(MACHINES[0])[10] == 0


def test_a_refuted_release_slashes_its_attesters_and_returns_the_stake():
    w = World(False)
    aid = anchored(w)
    with boa.env.prank(PEOPLE[3]):
        jid = w.r.challenge(aid, DIGESTS[0])
    assert [w.jury.excluded(jid, i) for i in range(3)] == MACHINES[:3]
    boa.env.time_travel(seconds=WEEK)
    assert not w.r.reproduced(aid, DIGESTS[0])
    with boa.reverts("wrong claim state"):
        w.r.releaseLock(aid, MACHINES[0])
    w.jury.deliver(jid, 0, False, PEOPLE[:2])
    assert not w.r.reproduced(aid, DIGESTS[0])
    assert w.r.credit(PEOPLE[3]) == STAKE
    assert w.r.credit(PEOPLE[0]) == FEE // 2 and w.r.credit(PEOPLE[1]) == FEE // 2
    for m in MACHINES[:3]:
        assert w.bond.machineOf(m)[9] == 0
    assert w.bond.credit(PEOPLE[3]) == 3 * (10 * SEAT // 2)


def test_an_upheld_release_pays_the_stake_to_its_attesters_and_a_failed_jury_returns_the_stake():
    w = World(False)
    aid = anchored(w)
    with boa.env.prank(PEOPLE[3]):
        jid = w.r.challenge(aid, DIGESTS[0])
    supply = w.token.totalSupply()
    w.jury.deliver(jid, 1, False, [])
    assert w.r.reproduced(aid, DIGESTS[0])
    # With no juror named, the fee and the remainder of the stake split are
    # burned (review T1): the supply drops by them and no one is credited.
    assert w.token.totalSupply() == supply - (FEE + STAKE - 3 * (STAKE // 3))
    assert w.token.balanceOf(w.r.address) == w.r.held() + w.r.totalCredit()
    aid2 = anchored(w, 1)
    before = w.r.credit(PEOPLE[3])
    with boa.env.prank(PEOPLE[3]):
        jid2 = w.r.challenge(aid2, DIGESTS[1])
    supply = w.token.totalSupply()
    w.jury.deliver(jid2, 0, True, [])
    # A failed jury returns the stake and burns the fee (review R1).
    assert w.r.credit(PEOPLE[3]) == before + STAKE
    assert w.token.totalSupply() == supply - FEE
    with boa.reverts("unknown jury"):
        w.jury.deliver(jid2, 0, True, [])
    # The claim can be challenged again, on a jury of its own (review R2).
    with boa.env.prank(PEOPLE[3]):
        jid3 = w.r.challenge(aid2, DIGESTS[1])
    cid = keccak(encode(["bytes32", "bytes32"], [aid2, DIGESTS[1]]))
    assert jid3 != jid2 and w.r.challenges(cid) == 2


def test_an_upheld_verdict_leaves_the_claim_reproduced_counted_or_not():
    """An upheld claim counts whether or not it counted when challenged
    (review R1): challenged before its window ended, and after."""
    for wait in (0, WEEK):
        w = World(False)
        aid = anchored(w)
        boa.env.time_travel(seconds=wait)
        with boa.env.prank(PEOPLE[3]):
            jid = w.r.challenge(aid, DIGESTS[0])
        cid = keccak(encode(["bytes32", "bytes32"], [aid, DIGESTS[0]]))
        assert w.r.claimOf(cid)[8] == (wait == WEEK)
        w.jury.deliver(jid, 1, False, [])
        assert w.r.claimOf(cid)[2] == 4 and not w.r.claimOf(cid)[8]
        assert w.r.reproduced(aid, DIGESTS[0])


def test_a_failed_jury_then_a_second_challenge_match():
    """A claim challenged, its jury failed, challenged again and upheld, on
    both registries with a jury that refuses a subject it already opened,
    as NoxJury does (review R2): without the per-claim counter on either
    side the second challenge is refused there. The Vyper registry burns
    the fee of the failed jury (review R1), where the reference credits it
    back."""
    got = []
    for reference in (False, True):
        w = World(reference)
        aid = anchored(w, 1)
        cid = keccak(encode(["bytes32", "bytes32"], [aid, DIGESTS[1]]))
        with boa.env.prank(PEOPLE[3]):
            first = w.r.challenge(aid, DIGESTS[1])
        w.jury.deliver(first, 0, True, [])
        with boa.env.prank(PEOPLE[3]):
            second = w.r.challenge(aid, DIGESTS[1])
        assert second != first
        w.jury.deliver(second, 1, False, [])
        refund = FEE if reference else 0
        got.append((w.r.challenges(cid), w.r.held(),
                    w.r.credit(PEOPLE[3]) - refund, w.r.reproduced(aid, DIGESTS[1])))
    assert got[0] == got[1] and got[0][0] == 2


def test_a_challenge_writes_its_effects_before_it_calls_the_jury():
    """Every write the jury id does not decide (the claim state, its
    challenger, fee and stake, and what the registry holds) comes before
    the call to the jury, on both registries: the jury sees the fee and the
    stake already held when it is called."""
    for reference in (False, True):
        w = World(reference)
        w.jury.watch()
        aid = anchored(w)
        with boa.env.prank(PEOPLE[3]):
            w.r.challenge(aid, DIGESTS[0])
        assert w.jury.heldSeen() == FEE + STAKE, "reference" if reference else "vyper"
