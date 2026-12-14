# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The edges of src/settle_disputes.vy: a contest at the end of its
window, what a score challenge needs and counts, a jury fee kept by one
winner or by none, a failed score jury, a deposit of one wei on either
verdict, a contest with no fee to pull, and a seller bonded with one wei."""

from types import SimpleNamespace

import boa
import pytest
from eth_abi import encode
from eth_utils import keccak

from conftest import fund
from jury_kit import mine_with_hashes, vote_all
from market import JURY_FEE, RELEASE, SEAT, Operator, build
from mix_kit import draw as mix_draw
from test_disputes import BUYER, PAYOUT, escrow, judge, jury_id

DAY = 86400
DEAD = "0x000000000000000000000000000000000000dEaD"


def court(token, team, **kw):
    m = build(token, team, **kw)
    m.ops = [Operator(m, f"dj{i}") for i in range(9)]
    m.court = SimpleNamespace(jury=m.jury, machines=[(o.machine, o.address) for o in m.ops])
    return m


@pytest.fixture
def m(token, team):
    return court(token, team)


def scored(m, stake=SEAT, fee=JURY_FEE):
    seller = m.ops[0]
    lst = seller.listing(1, 10**18, PAYOUT)
    lid = seller.list(m, lst[:6] + (keccak(b"score claim"),) + (stake,) + lst[8:])
    challenger = boa.env.generate_address("challenger")
    fund(m.token, m.s, challenger, stake + fee)
    with boa.env.prank(challenger):
        m.s.challengeScore(lid)
    return lid, challenger, jury_id(m, 3, keccak(encode(["bytes32", "uint256"], [lid, 0])))


def dead(m):
    return [(x.amount, x.reason) for x in m.jury.get_logs(include_child_logs=True)
            if type(x).__name__ == "SentToDead"]


def test_a_contest_at_the_end_of_the_window_is_late(m):
    seller = m.ops[0]
    lid = seller.list(m, seller.listing(3, 10**18, PAYOUT))
    fund(m.token, m.s, BUYER, 10**18 + JURY_FEE)
    with boa.env.prank(BUYER):
        oid = m.s.buyEscrowed(lid, 10**18)
    boa.env.evm.patch.timestamp = m.s.orderOf(oid)[2]
    with boa.env.prank(BUYER), boa.reverts("too late"):
        m.s.contest(oid)


def test_a_score_challenge_needs_an_active_listing_with_a_claim(m):
    seller = m.ops[0]
    plain = seller.list(m, seller.listing(1, 10**18, PAYOUT))
    with boa.reverts("wrong state"):
        m.s.challengeScore(plain)
    lst = seller.listing(1, 10**18, PAYOUT, salt=b"\x02" * 32)
    claimed = seller.list(m, lst[:6] + (keccak(b"score claim"),) + lst[7:])
    with boa.env.prank(seller.address):
        m.s.delist(claimed)
    with boa.reverts("wrong state"):
        m.s.challengeScore(claimed)


def test_a_score_challenge_is_counted_once(m):
    lid, _, _ = scored(m)
    assert m.s.scoreChallenges(lid) == 1


def test_one_winning_juror_takes_the_whole_fee_and_one_work_unit(m):
    _, oid = escrow(m, 10**19)
    jid = jury_id(m, 2, oid)
    mine_with_hashes(6)
    mix_draw(m.jury, jid)
    jurors = vote_all(m.court, jid, [3, 3, 5, 5, 1])
    boa.env.time_travel(seconds=2 * DAY)
    m.jury.resolve(jid)
    boa.env.time_travel(seconds=2 * DAY)
    m.jury.finalize(jid)
    winner = m.bond.ownerOf(jurors[4])
    assert dead(m) == []
    assert m.s.credit(winner) == JURY_FEE and m.s.weight_of(m.s.epoch_now(), 1, winner) == 1


def test_no_winning_juror_sends_the_whole_fee_to_dead(m):
    _, oid = escrow(m, 10**19)
    before = m.token.balanceOf(DEAD)
    judge(m, jury_id(m, 2, oid), [3, 3, 5, 5, 9])
    assert dead(m) == [(JURY_FEE, 1)]
    assert m.token.balanceOf(DEAD) - before == JURY_FEE


def test_a_failed_score_jury_refunds_the_fee_and_the_deposit(m):
    lid, challenger, jid = scored(m)
    for _ in range(2):
        mine_with_hashes(6)
        mix_draw(m.jury, jid)
        vote_all(m.court, jid, [1] * 5, reveal={0})
        boa.env.time_travel(seconds=2 * DAY)
        m.jury.resolve(jid)
    assert m.s.credit(challenger) == SEAT + JURY_FEE and m.s.held() == 0


@pytest.mark.parametrize("holds", [True, False])
def test_a_deposit_of_one_wei_goes_where_the_verdict_says(token, team, holds):
    m = court(token, team, seat=1)
    lid, challenger, jid = scored(m, stake=1)
    judge(m, jid, [1 if holds else 0] * 5)
    assert m.s.credit(PAYOUT if holds else challenger) == 1
    assert m.s.held() == 0


def test_a_contest_with_no_fee_pulls_nothing(token, team):
    m = court(token, team, jury_fee=0)
    seller = m.ops[0]
    lid = seller.list(m, seller.listing(3, 10**18, PAYOUT))
    fund(m.token, m.s, BUYER, 10**18)
    with boa.env.prank(BUYER):
        oid = m.s.buyEscrowed(lid, 10**18)
        m.s.contest(oid)
    assert m.s.orderOf(oid)[3] == 2 and m.s.held() == 10**18


def test_a_seller_with_a_bond_of_one_wei_is_slashed_on_a_lost_contest(token, team):
    m = court(token, team, seat=1)
    seller = m.ops[0]
    m.bond.enrol(seller.machine, seller.address, RELEASE, 1)
    lst = seller.listing(3, 10**18, PAYOUT)
    lid = seller.list(m, lst[:7] + (1,) + lst[8:])
    fund(m.token, m.s, BUYER, 10**18 + JURY_FEE)
    with boa.env.prank(BUYER):
        oid = m.s.buyEscrowed(lid, 10**18)
        m.s.contest(oid)
    judge(m, jury_id(m, 2, oid), [0] * 5)
    assert m.bond.machineOf(seller.machine)[3] == 4 and m.bond.machineOf(seller.machine)[9] == 0
    assert m.s.credit(BUYER) == 10**18
