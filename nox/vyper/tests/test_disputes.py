# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Disputes and bounties judged by the real NoxJury (E5, E6): a contested
delivery upheld or refunded with a slash, a lost score challenge, a bounty
won by its earliest passing claim with the fixed split, a lapsed bounty
shared by the claimants, and a failed jury voiding a bounty."""

from types import SimpleNamespace

import boa
import pytest
from eth_abi import encode
from eth_utils import keccak

import spec
from conftest import fund
from jury_kit import DAY, mine_with_hashes, vote_all
from market import JURY_FEE, SEAT, Operator, build
from mix_kit import draw as mix_draw

BUYER = boa.env.generate_address("dbuyer")
PAYOUT = boa.env.generate_address("dpayout")
TAG_VAULT = keccak(b"NONOS.nox.vault.v1")


@pytest.fixture
def m(token, team):
    m = build(token, team)
    m.ops = [Operator(m, f"dj{i}") for i in range(9)]
    m.court = SimpleNamespace(jury=m.jury, machines=[(o.machine, o.address) for o in m.ops])
    return m


def judge(m, jid, votes, reveal=None):
    mine_with_hashes(6)
    mix_draw(m.jury, jid)
    vote_all(m.court, jid, votes, reveal)
    boa.env.time_travel(seconds=2 * DAY)
    m.jury.resolve(jid)
    if m.jury.decisionOf(jid)[0] == 1:
        boa.env.time_travel(seconds=2 * DAY)
        m.jury.finalize(jid)


def escrow(m, price):
    seller = m.ops[0]
    lid = seller.list(m, seller.listing(3, price, PAYOUT))
    fund(m.token, m.s, BUYER, price + JURY_FEE)
    with boa.env.prank(BUYER):
        oid = m.s.buyEscrowed(lid, price)
        m.s.contest(oid)
    return seller, oid


def jury_id(m, kind, subject):
    return keccak(encode(["bytes32", "uint256", "address", "uint8", "bytes32", "uint8"],
                         [keccak(b"NONOS.nox.jury.v1"), boa.env.evm.patch.chain_id,
                          m.jury.address, kind, subject, 0]))


def bounty_id(m, poster, nonce):
    return keccak(encode(["bytes32", "uint256", "address", "address", "uint256"],
                         [keccak(b"NONOS.nox.bounty.v1"), boa.env.evm.patch.chain_id,
                          m.s.address, poster, nonce]))


@pytest.mark.parametrize("holds", [True, False])
def test_contested_delivery(m, holds):
    price = 10**19
    seller, oid = escrow(m, price)
    judge(m, jury_id(m, 2, oid), [1 if holds else 0] * 5)
    o = m.s.orderOf(oid)
    if holds:
        assert o[3] == 3 and m.s.credit(PAYOUT) == price - price // 10
    else:
        assert o[3] == 4 and m.s.credit(BUYER) == price
        assert m.bond.machineOf(seller.machine)[9] == 0
    assert m.s.held() == 0


def test_bounty_won_by_earliest_passing_claim(m):
    reward = 10**20
    vh, vk = keccak(b"tests"), keccak(b"key")
    poster = boa.env.generate_address("poster")
    bid = bounty_id(m, poster, 0)
    fund(m.token, m.s, poster, reward + JURY_FEE)
    now = boa.env.evm.patch.timestamp
    with boa.env.prank(poster):
        assert m.s.post(keccak(encode(["bytes32"] * 4, [TAG_VAULT, bid, vh, vk])),
                        reward, now + DAY, now + 3 * DAY) == bid
    a, b = m.ops[0], m.ops[1]
    for op in (a, b):
        st, sig = op.statement(4, bid, keccak(op.address.encode()))
        m.s.claimBounty(bid, st, sig)
    with boa.reverts("already claimed"):
        st, sig = a.statement(4, bid, keccak(a.address.encode()))
        m.s.claimBounty(bid, st, sig)
    assert m.bond.machineOf(a.machine)[10] == SEAT
    with boa.env.prank(poster), boa.reverts("too early"):
        m.s.openVault(bid, vh, vk)
    boa.env.time_travel(seconds=DAY)
    with boa.env.prank(poster), boa.reverts("vault mismatch"):
        m.s.openVault(bid, vh, keccak(b"wrong"))
    with boa.env.prank(poster):
        m.s.openVault(bid, vh, vk)
    jid = jury_id(m, 1, bid)
    assert a.machine in m.jury.panelOf(jid)[13] and b.machine in m.jury.panelOf(jid)[13]
    judge(m, jid, [2, 2, 2, 3, 0])
    fee, work, creators, team = spec.split(reward)
    assert m.s.credit(b.address) == reward - fee
    assert m.s.credit(a.address) == 0
    assert m.bond.machineOf(a.machine)[10] == 0 and m.bond.machineOf(b.machine)[10] == 0
    assert m.s.bountyOf(bid)[3] == 3 and m.s.held() == 0


def test_lapsed_bounty_goes_to_claimants(m):
    reward = 10**20 + 1
    poster = boa.env.generate_address("lposter")
    fund(m.token, m.s, poster, reward + JURY_FEE)
    now = boa.env.evm.patch.timestamp
    with boa.env.prank(poster):
        bid = m.s.post(b"\x01" * 32, reward, now + DAY, now + 2 * DAY)
    a, b = m.ops[0], m.ops[1]
    for op in (a, b):
        st, sig = op.statement(4, bid, b"\x02" * 32)
        m.s.claimBounty(bid, st, sig)
    with boa.reverts("too early"):
        m.s.lapseBounty(bid)
    boa.env.time_travel(seconds=2 * DAY)
    m.s.lapseBounty(bid)
    pot = reward + JURY_FEE
    assert m.s.credit(a.address) == pot - pot // 2 and m.s.credit(b.address) == pot // 2
    assert m.s.held() == 0


def test_lost_score_challenge_slashes_and_delists(m):
    seller = m.ops[0]
    lst = seller.listing(1, 10**18, PAYOUT)
    lst = lst[:6] + (keccak(b"score claim"),) + lst[7:]
    lid = seller.list(m, lst)
    challenger = boa.env.generate_address("challenger")
    fund(m.token, m.s, challenger, SEAT + JURY_FEE)
    with boa.env.prank(challenger):
        m.s.challengeScore(lid)
    assert m.s.held() == SEAT + JURY_FEE
    judge(m, jury_id(m, 3, keccak(encode(["bytes32", "uint256"], [lid, 0]))), [0] * 5)
    assert m.s.credit(challenger) == SEAT
    assert m.bond.machineOf(seller.machine)[9] == 0
    assert not m.s.listingOf(lid)[2] and m.s.held() == 0


def test_failed_jury_voids_bounty(m):
    reward = 10**20
    poster = boa.env.generate_address("vposter")
    bid = bounty_id(m, poster, 0)
    vh, vk = keccak(b"t"), keccak(b"k")
    fund(m.token, m.s, poster, reward + JURY_FEE)
    now = boa.env.evm.patch.timestamp
    with boa.env.prank(poster):
        m.s.post(keccak(encode(["bytes32"] * 4, [TAG_VAULT, bid, vh, vk])), reward,
                 now + DAY, now + 3 * DAY)
    st, sig = m.ops[0].statement(4, bid, b"\x03" * 32)
    m.s.claimBounty(bid, st, sig)
    boa.env.time_travel(seconds=DAY)
    with boa.env.prank(poster):
        m.s.openVault(bid, vh, vk)
    jid = jury_id(m, 1, bid)
    for _ in range(2):
        mine_with_hashes(6)
        mix_draw(m.jury, jid)
        vote_all(m.court, jid, [1] * 5, reveal={0})
        boa.env.time_travel(seconds=2 * DAY)
        m.jury.resolve(jid)
    assert m.s.credit(poster) == reward + JURY_FEE
    assert m.s.bountyOf(bid)[3] == 3 and m.s.held() == 0
    assert m.bond.machineOf(m.ops[0].machine)[10] == 0


DEAD = "0x000000000000000000000000000000000000dEaD"


def test_a_jury_fee_remainder_is_sent_to_dead_not_the_team(m):
    """Review T1b: three winning jurors split the jury fee; what the split
    leaves goes to the unspendable DEAD address, with SentToDead, and the
    team is credited only its share of the sale fee. The supply is not
    reduced, unlike the burns of review T1."""
    price = 10**19
    _, oid = escrow(m, price)
    assert JURY_FEE % 3 != 0
    dead, supply = m.token.balanceOf(DEAD), m.token.totalSupply()
    judge(m, jury_id(m, 2, oid), [1, 1, 1, 0, 0])
    rest = JURY_FEE - JURY_FEE // 3 * 3
    assert m.token.balanceOf(DEAD) - dead == rest
    assert m.token.totalSupply() == supply
    assert m.s.credit(m.team) == price // 10 * 3 // 10
    logs = [x for x in m.jury.get_logs(include_child_logs=True)
            if type(x).__name__ == "SentToDead"]
    assert [(x.amount, x.reason) for x in logs] == [(rest, 2)]
    assert m.s.held() == 0


def test_verdict_for_unknown_dispute_refused(m):
    with boa.env.prank(m.jury.address), boa.reverts("unknown dispute"):
        m.s.onVerdict(b"\x09" * 32, 1, False, [])
    with boa.reverts("not jury"):
        m.s.onVerdict(b"\x09" * 32, 1, False, [])
