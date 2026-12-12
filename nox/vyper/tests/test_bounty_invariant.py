# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxProofBounty under random sequences of every call: posts with and
without sealed tests, commits, reveals, judging, seals of first and appeal
panels, verdicts of every kind from the test jury, withdrawals and time.
After every step the results of the Lean model hold on the contract:

- bounty_balance (P14, BountyRun.lean): the balance is the total credit
  plus what is held;
- bounty_held (P15): what is held is the reward and fee of every bounty not
  closed;
- bounty_cover: the credit of every account the run touched sums to the
  total credit;
- payout_whole: a closing credits or burns exactly the reward and the
  fee (review T1: what the model gives its sink is burned);
- closes_once: a closed bounty never changes again;
- no_proof_refund (P8): judging with nothing revealed credits the poster
  the reward and the fee;
- default_pays_claimants (P22, P24): a default credits only the owners
  of revealed claimants and the majority jurors, and burns the rest;
- every claim lock is released when its bounty closes, and no token is
  made or lost but what is burned.
NOX_DEEP raises the number of sequences (conftest.runs)."""

import boa
from eth_utils import keccak
from hypothesis import event, settings, strategies as st
from hypothesis.stateful import invariant, precondition, rule

import bounty_kit as bk
from conftest import Fresh, load, runs

DAY = bk.DAY
JURORS = [keccak(b"inv-juror%d" % i) for i in range(5)]


class Bounty(Fresh):
    def __init__(self):
        super().__init__()
        self.token = load("token.vy", 0)
        self.w = bk.deploy(self.token)
        self.burned = 0
        self.posters = [boa.env.generate_address(f"inv-poster{i}") for i in range(2)]
        self.machines = [self.w.enrol(f"inv{i}") for i in range(6)]
        self.jurors = [boa.env.generate_address(f"inv-j{i}") for i in range(3)]
        for i, j in enumerate(JURORS):
            self.w.bond.enrol(j, self.machines[i][1], bk.RELEASE, 1)
        self.bids, self.jids, self.closed = [], {}, {}
        self.people = self.posters + self.jurors + \
            [self.w.bond.ownerOf(m) for m, _ in self.machines]
        self.days = 0
        self.minted = self.token.totalSupply()

    def _try(self, who, fn, *args):
        try:
            with boa.env.prank(who):
                return True, fn(*args)
        except boa.BoaError:  # a refusal; any other error fails
            return False, None

    def _pick(self, i):
        return self.bids[i % len(self.bids)] if self.bids else b"\x00" * 32

    def _credits(self):
        return {a: self.w.b.credit(a) for a in self.people}

    @precondition(lambda self: len(self.bids) < 6)
    @rule(who=st.integers(0, 1), sealed=st.booleans(), reward=st.integers(1, 10**21))
    def post(self, who, sealed, reward):
        p = self.posters[who]
        self.token.mint(p, reward + bk.JURY_FEE)
        self.minted += reward + bk.JURY_FEE
        self._try(p, self.token.approve, self.w.b.address, reward + bk.JURY_FEE)
        t = bk.now()
        fn = self.w.b.postSealed if sealed else self.w.b.post
        ok, bid = self._try(p, fn, keccak(b"s"), reward, t + DAY, t + 2 * DAY)
        if ok:
            self.bids.append(bid)

    @precondition(lambda self: len(self.bids) < 6)
    @rule(sealed=st.booleans(), reward=st.integers(1, 10**21), claims=st.integers(0, 63),
          reveals=st.integers(0, 63), seal=st.booleans(), failed=st.booleans(),
          bits=st.integers(0, 255), n=st.integers(0, 3))
    def round(self, sealed, reward, claims, reveals, seal, failed, bits, n):
        """A whole bounty, each step a random choice, other rules free to
        interleave with the bounties it leaves open."""
        self.post(0, sealed, reward)
        if len(self.bids) == 0:
            return
        i = len(self.bids) - 1
        for m in range(6):
            if claims >> m & 1:
                self.commit(i, m)
        boa.env.time_travel(seconds=DAY)
        for m in range(6):
            if reveals >> m & 1:
                self.reveal(i, m)
        boa.env.time_travel(seconds=2 * DAY)
        self.judge(i)
        if seal:
            self.seal(i, False)
        self.verdict(i, failed, bits, n)

    @rule(i=st.integers(0, 50), m=st.integers(0, 5))
    def commit(self, i, m):
        bid = self._pick(i)
        mid, op = self.machines[m]
        c = bk.proof_commit(bid, mid, keccak(mid), keccak(b"salt"))
        if self._try(op, self.w.b.commit, bid, mid, c)[0]:
            event("commit")

    @rule(i=st.integers(0, 50), m=st.integers(0, 5))
    def reveal(self, i, m):
        bid = self._pick(i)
        mid, op = self.machines[m]
        if self._try(op, self.w.b.reveal, bid, mid, keccak(mid), keccak(b"salt"))[0]:
            event("reveal")

    @rule(i=st.integers(0, 50))
    def judge(self, i):
        bid = self._pick(i)
        b = self.w.b.bountyOf(bid)
        before = self._credits()
        total = self.w.b.totalCredit()
        ok, jid = self._try(self.posters[0], self.w.b.judge, bid)
        if not ok:
            return
        if jid == b"\x00" * 32:
            event("judged: nothing revealed")
            assert self.w.b.totalCredit() - total == b[2] + b[3], "payout_whole"
            after = self._credits()
            assert {a for a in after if after[a] != before[a]} <= {b[0]}
            assert after[b[0]] - before[b[0]] == b[2] + b[3], "no_proof_refund"
        else:
            event("judged: jury opened")
            self.jids[bid] = jid
            self.w.jury.draw_panel(jid, JURORS, bk.now() + DAY)

    @rule(i=st.integers(0, 50), appeal=st.booleans())
    def seal(self, i, appeal):
        bid = self._pick(i)
        if bid not in self.jids:
            return
        pid = self.jids[bid]
        if appeal:
            pid = keccak(b"appeal" + bid)
            self.w.jury.set_appeal(pid, self.jids[bid])
            self.w.jury.draw_panel(pid, JURORS, bk.now() + DAY)
        poster = self.w.b.bountyOf(bid)[0]
        if self._try(poster, self.w.b.seal, bid, pid, (b"",) * 5)[0]:
            event("sealed")

    @rule(i=st.integers(0, 50), failed=st.booleans(), bits=st.integers(0, 255),
          n=st.integers(0, 3))
    def verdict(self, i, failed, bits, n):
        bid = self._pick(i)
        if bid not in self.jids:
            return
        b = self.w.b.bountyOf(bid)
        jid = self.jids[bid]
        before, total = self._credits(), self.w.b.totalCredit()
        supply = self.token.totalSupply()
        ok, _ = self._try(self.posters[0], self.w.jury.deliver, jid, bits, failed, self.jurors[:n])
        if not ok:
            return
        burned = supply - self.token.totalSupply()
        self.burned += burned
        assert self.w.b.totalCredit() - total + burned == b[2] + b[3], "payout_whole"
        after = self._credits()
        gained = {a for a in after if after[a] != before[a]}
        unsealed = b[13] and self.w.b.sealOf(jid) == b"\x00" * 32
        default = (failed and unsealed) or (not failed and (unsealed or (b[13] and bits >> 7 & 1)))
        if default:
            event("verdict: default")
            owners = {self.w.bond.ownerOf(b[10][k]) for k in range(b[8]) if b[9] >> k & 1}
            assert gained <= owners | set(self.jurors[:n]), \
                "default_pays_claimants"
        else:
            event("verdict: " + ("failed" if failed else "decided"))

    @rule(who=st.integers(0, 20))
    def withdraw(self, who):
        a = self.people[who % len(self.people)]
        self._try(a, self.w.b.withdrawCredit, a)

    @precondition(lambda self: self.days < 30)
    @rule(seconds=st.sampled_from([3600, DAY, 2 * DAY]))
    def wait(self, seconds):
        boa.env.time_travel(seconds=seconds)
        self.days += seconds // DAY

    @invariant()
    def bounty_balance(self):
        b = self.w.b
        assert self.token.balanceOf(b.address) == b.totalCredit() + b.held()

    @invariant()
    def bounty_held(self):
        held = 0
        for bid in self.bids:
            r = self.w.b.bountyOf(bid)
            if r[7] != 3:
                held += r[2] + r[3]
        assert self.w.b.held() == held

    @invariant()
    def bounty_cover(self):
        assert sum(self.w.b.credit(a) for a in self.people) == self.w.b.totalCredit()

    @invariant()
    def closes_once_and_releases_locks(self):
        locks = {m: 0 for m, _ in self.machines}
        for bid in self.bids:
            r = tuple(self.w.b.bountyOf(bid))
            if bid in self.closed:
                assert r == self.closed[bid], "closes_once"
            elif r[7] == 3:
                self.closed[bid] = r
            if r[7] != 3:
                for k in range(r[8]):
                    locks[r[10][k]] += r[4]
        for m, want in locks.items():
            assert self.w.bond.machineOf(m)[10] == want

    @invariant()
    def no_token_made_or_lost(self):
        holders = set(map(str, self.people + [self.w.b.address]))
        assert sum(self.token.balanceOf(a) for a in holders) == self.token.totalSupply()
        assert self.token.totalSupply() + self.burned == self.minted


TestBounty = Bounty.TestCase
TestBounty.settings = settings(max_examples=runs(30), stateful_step_count=30, deadline=None)
