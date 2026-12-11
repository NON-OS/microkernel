# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxMachineBond under fuzzed runs of every state change it has: top-ups,
warming, exits, withdrawals, locks and unlocks by a client, equivocation
proved by anyone, slashes by a locker, forfeits by the jury, harvests,
credit withdrawals, a release that stops or starts counting, the end of the
genesis period, prunes and the passage of time. After every step: every token
the bond holds is a bond, a credit, reserved or carried, to the wei; the
pending harvests never exceed what is reserved; no lock exceeds its bond;
the active bond, the bonded total and the draw weight are each the sum of
what they count, and each draw weight follows the capped rule of review J2:
the stored weight and its genesis bit, every leaf of the draw tree, and the
count and genesis count of slots with weight, with genesis count at most the
count (review J2)."""

import boa
from hypothesis import settings, strategies as st
from hypothesis.stateful import RuleBasedStateMachine, invariant, rule

from bond_kit import ANCHOR, MIN_BOND, Kit, drawn
from conftest import load, runs

N = 5
EPOCH_BLOCKS = 7200
ZERO = b"\x00" * 32
GENESIS_PERIOD = 180 * 86400
PROVER = boa.env.generate_address("prover")


class Bond(RuleBasedStateMachine):
    def __init__(self):
        super().__init__()
        self.k = Kit(load("token.vy", 0), N, genesis=True)
        # Even machines on the genesis release, odd ones on the anchored one.
        self.mids = [self.k.register(i, (i + 1) * MIN_BOND,
                                     anchor=ZERO if i % 2 == 0 else ANCHOR) for i in range(N)]
        self.live = True
        self.owners = [self.k.b.ownerOf(m) for m in self.mids]

    def m(self, i):
        return self.k.b.machineOf(self.mids[i])

    def ok(self, f):
        try:
            f()
        except boa.BoaError:
            pass

    @rule(i=st.integers(0, N - 1), amount=st.integers(1, 3 * MIN_BOND))
    def top_up(self, i, amount):
        o = self.owners[i]
        self.k.token.mint(o, amount)
        with boa.env.prank(o):
            self.k.token.approve(self.k.b.address, amount)
            self.ok(lambda: self.k.b.topUpBond(self.mids[i], amount))

    @rule(i=st.integers(0, N - 1))
    def warm(self, i):
        self.ok(lambda: self.k.b.warm(self.mids[i]))

    @rule(i=st.integers(0, N - 1))
    def exit(self, i):
        with boa.env.prank(self.owners[i]):
            self.ok(lambda: self.k.b.requestExit(self.mids[i]))

    @rule(i=st.integers(0, N - 1))
    def withdraw_bond(self, i):
        with boa.env.prank(self.owners[i]):
            self.ok(lambda: self.k.b.withdrawBond(self.mids[i]))

    @rule(i=st.integers(0, N - 1), amount=st.integers(0, 2 * MIN_BOND), lock=st.booleans())
    def lock(self, i, amount, lock):
        f = self.k.reg.lock if lock else self.k.reg.unlock
        self.ok(lambda: f(self.k.b.address, self.mids[i], amount))

    @rule(i=st.integers(0, N - 1))
    def equivocate(self, i):
        a, ga = self.k.statement(i, body=b"\x01" * 32)
        b, gb = self.k.statement(i, body=b"\x02" * 32)
        with boa.env.prank(PROVER):
            self.ok(lambda: self.k.b.proveEquivocation(a, ga, b, gb))

    @rule(i=st.integers(0, N - 1))
    def slash(self, i):
        self.ok(lambda: self.k.reg.slash(self.k.b.address, self.mids[i], PROVER))

    @rule(losers=st.lists(st.integers(0, N - 1), max_size=5), each=st.integers(0, 2 * MIN_BOND),
          w=st.integers(0, 3))
    def forfeit(self, losers, each, w):
        with boa.env.prank(self.k.jury):
            self.ok(lambda: self.k.b.forfeit([self.mids[i] for i in losers], each,
                                             self.owners[:w]))

    @rule(i=st.integers(0, N - 1))
    def harvest(self, i):
        self.ok(lambda: self.k.b.claimRewards(self.mids[i]))

    @rule(i=st.integers(0, N + 1))
    def withdraw_credit(self, i):
        who = (self.owners + [PROVER, self.k.outside])[i]
        with boa.env.prank(who):
            self.ok(lambda: self.k.b.withdrawCredit(who))

    @rule(days=st.integers(0, 25))
    def wait(self, days):
        boa.env.time_travel(seconds=days * 86400)
        self.prune_all()

    @rule(live=st.booleans())
    def release(self, live):
        """The anchored release stops or starts counting; anyone prunes."""
        self.k.reg.set_live(ANCHOR, self.k.release, live)
        self.live = live
        self.prune_all()

    @rule(i=st.integers(0, N - 1))
    def prune(self, i):
        self.k.b.prune(self.mids[i])

    def prune_all(self):
        for mid in self.mids:
            self.k.b.prune(mid)

    def counts(self, i):
        """Whether machine i is on a release that counts now."""
        if i % 2 == 0:
            return boa.env.evm.patch.timestamp < self.k.b.genesis() + GENESIS_PERIOD
        return self.live

    @invariant()
    def accounts(self):
        b = self.k.b
        ms = [self.m(i) for i in range(N)]
        credits = sum(b.credit(a) for a in self.owners + [PROVER, self.k.outside])
        assert b.totalCredit() == credits and b.solvent()
        assert self.k.token.balanceOf(b.address) == (b.totalBonded() + credits + b.reserved()
                                                     + b.undistributed())
        assert sum(b.pendingRewards(m) for m in self.mids) <= b.reserved()
        assert all(m[10] <= m[9] for m in ms)
        assert b.totalActiveBond() == sum(m[9] for m in ms if m[3] == 1)
        assert b.totalBonded() == sum(m[9] for m in ms if m[3] in (1, 2))
        # The draw reads the weights as the epoch began (review J1): in the
        # next epoch they are the weights of now. Each is the warmed bond
        # capped at 6 minimum bonds, for an active machine with warmed bond
        # at least the minimum and free bond at least the seat lock, and
        # zero otherwise (review J2).
        want = [weight(b, m, mid) if self.counts(i) else 0
                for i, (m, mid) in enumerate(zip(ms, self.mids))]
        assert [drawn(b, mid) for mid in self.mids] == want
        raw = [b.eval(f"bond_state.drawn[0x{bytes(mid).hex()}]") & 1 for mid in self.mids]
        gen = [int(w != 0 and i % 2 == 0) for i, w in enumerate(want)]
        assert raw == gen, "the genesis bit is set exactly on weighted genesis slots"
        patch = boa.env.evm.patch
        now = patch.block_number
        patch.block_number = now + EPOCH_BLOCKS
        try:
            nxt = b.drawWeight()
            cw, gw, _ = b.drawCounts()
            tag = patch.block_number // EPOCH_BLOCKS + 1
            mask = 2**112 - 1
            a = (cw >> 112) & mask if cw >> 224 >= tag else cw & mask
            g = (gw >> 112) & mask if gw >> 224 >= tag else gw & mask
            # Every leaf of the tree: the slot ranges, in slot order, hold
            # exactly the stored weights.
            cum = 0
            for m, mid, w in sorted(zip(ms, self.mids, want), key=lambda x: x[0][1]):
                if w:
                    assert b.sample(cum) == mid and b.sample(cum + w - 1) == mid
                    cum += w
            assert cum == nxt
        finally:
            patch.block_number = now
        assert nxt == sum(want) and a == sum(1 for w in want if w) and g == sum(gen)
        assert g <= a


def weight(b, m, mid):
    if m[3] != 1:
        return 0
    warmed = m[9] - b.warming(mid)
    owed, debt = b.owingOf(mid)
    free = max(m[9] - m[10] - owed - debt, 0)
    if warmed < MIN_BOND or free < MIN_BOND // 10:
        return 0
    return min(warmed, 6 * MIN_BOND)


TestBond = Bond.TestCase
TestBond.settings = settings(max_examples=runs(40), stateful_step_count=40, deadline=None)
