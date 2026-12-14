# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The edges of the settlement bounty, src/settle_bounties.vy and
src/settle_bounty_close.vy: each window at its second, a reward of one
wei, the nonce of the next bounty, the state and outcome each path stores
or logs, the bound of eight claims, the panel exclusions, a lapse of
none or one claim, and a verdict bit past the claims."""

from types import SimpleNamespace

import boa
import pytest
from eth_abi import encode
from eth_utils import keccak

from conftest import fund
from market import JURY_FEE, Operator, build
from test_disputes import TAG_VAULT, bounty_id, judge, jury_id

DAY = 86400
REWARD = 10**20
B_OPEN, B_JUDGING, B_CLOSED = 1, 2, 3
WON, UNMET, LAPSED, VOID = 1, 2, 3, 4
VH, VK = keccak(b"tests"), keccak(b"key")


@pytest.fixture
def m(token, team):
    m = build(token, team)
    m.ops = [Operator(m, f"dj{i}") for i in range(9)]
    m.court = SimpleNamespace(jury=m.jury, machines=[(o.machine, o.address) for o in m.ops])
    m.poster = boa.env.generate_address("bposter")
    return m


def post(m, reward=REWARD, claim_for=DAY, reveal_after=2 * DAY, nonce=0):
    bid = bounty_id(m, m.poster, nonce)
    fund(m.token, m.s, m.poster, reward + JURY_FEE)
    now = boa.env.evm.patch.timestamp
    with boa.env.prank(m.poster):
        m.s.post(keccak(encode(["bytes32"] * 4, [TAG_VAULT, bid, VH, VK])), reward,
                 now + claim_for, now + claim_for + reveal_after)
    return bid, now + claim_for, now + claim_for + reveal_after


def claim(m, i, bid):
    st, sig = m.ops[i].statement(4, bid, keccak(b"solution %d" % i))
    m.s.claimBounty(bid, st, sig)


def outcomes(logs):
    return [(x.outcome, x.winner) for x in logs if type(x).__name__ == "BountyClosed"]


def test_the_claim_window_must_end_after_now_and_the_reveal_a_day_later(m):
    fund(m.token, m.s, m.poster, 3 * (REWARD + JURY_FEE))
    now = boa.env.evm.patch.timestamp
    with boa.env.prank(m.poster):
        with boa.reverts("bad windows"):
            m.s.post(b"\x01" * 32, REWARD, now, now + DAY)
        with boa.reverts("bad windows"):
            m.s.post(b"\x01" * 32, REWARD, now + 1, now + DAY)
        with boa.reverts("zero amount"):
            m.s.post(b"\x01" * 32, 0, now + 1, now + 1 + DAY)
        m.s.post(b"\x01" * 32, REWARD, now + 1, now + 1 + DAY)


def test_a_reward_of_one_wei_is_held_whole_and_the_next_bounty_takes_the_next_nonce(m):
    bid, _, _ = post(m, reward=1)
    assert m.s.held() == 1 + JURY_FEE == m.token.balanceOf(m.s.address)
    assert m.token.balanceOf(m.poster) == 0
    assert m.s.bountyOf(bid)[3] == B_OPEN and len(m.s.bountyOf(bid)[9]) == 8
    post(m)
    assert m.s.bountyOf(bounty_id(m, m.poster, 1))[0] == m.poster


def test_a_claim_at_the_end_of_its_window_is_late(m):
    bid, claim_end, _ = post(m)
    boa.env.evm.patch.timestamp = claim_end
    with boa.reverts("too late"):
        claim(m, 0, bid)


def test_eight_claims_are_taken_and_a_ninth_refused(m):
    bid, _, _ = post(m)
    for i in range(8):
        claim(m, i, bid)
    with boa.reverts("too many claims"):
        claim(m, 8, bid)


def test_a_vault_opened_at_the_end_of_its_window_is_late(m):
    bid, _, reveal_end = post(m)
    claim(m, 0, bid)
    boa.env.evm.patch.timestamp = reveal_end
    with boa.env.prank(m.poster), boa.reverts("too late"):
        m.s.openVault(bid, VH, VK)


def test_an_opened_vault_judges_without_the_claimants_and_a_win_logs_it(m):
    bid, _, _ = post(m)
    claim(m, 0, bid)
    claim(m, 1, bid)
    boa.env.time_travel(seconds=DAY)
    with boa.env.prank(m.poster):
        m.s.openVault(bid, VH, VK)
    jid = jury_id(m, 1, bid)
    assert m.s.bountyOf(bid)[3] == B_JUDGING
    assert list(m.jury.panelOf(jid)[13]) == [m.ops[0].machine, m.ops[1].machine]
    judge(m, jid, [2] * 5)
    assert outcomes(m.jury.get_logs(include_child_logs=True)) == [(WON, m.ops[1].machine)]
    b = m.s.bountyOf(bid)
    assert (b[3], b[7]) == (B_CLOSED, 0)


def test_a_verdict_bit_past_the_claims_leaves_the_bounty_unmet(m):
    bid, _, _ = post(m)
    claim(m, 0, bid)
    claim(m, 1, bid)
    boa.env.time_travel(seconds=DAY)
    with boa.env.prank(m.poster):
        m.s.openVault(bid, VH, VK)
    judge(m, jury_id(m, 1, bid), [4] * 5)
    assert outcomes(m.jury.get_logs(include_child_logs=True)) == [(UNMET, b"\x00" * 32)]
    assert m.s.credit(m.poster) == REWARD and m.s.held() == 0


def test_an_unclaimed_bounty_is_void_at_the_vault_and_at_a_lapse(m):
    bid, _, _ = post(m)
    boa.env.time_travel(seconds=DAY)
    with boa.env.prank(m.poster):
        m.s.openVault(bid, VH, VK)
    assert outcomes(m.s.get_logs()) == [(VOID, b"\x00" * 32)]
    bid, _, _ = post(m, nonce=1)
    boa.env.time_travel(seconds=3 * DAY)
    m.s.lapseBounty(bid)
    assert outcomes(m.s.get_logs()) == [(VOID, b"\x00" * 32)]
    assert m.s.credit(m.poster) == 2 * (REWARD + JURY_FEE)


def test_a_lapse_with_one_claim_pays_that_claimant(m):
    bid, _, _ = post(m)
    claim(m, 0, bid)
    boa.env.time_travel(seconds=3 * DAY)
    m.s.lapseBounty(bid)
    assert outcomes(m.s.get_logs()) == [(LAPSED, b"\x00" * 32)]
    assert m.s.credit(m.ops[0].address) == REWARD + JURY_FEE and m.s.credit(m.poster) == 0
