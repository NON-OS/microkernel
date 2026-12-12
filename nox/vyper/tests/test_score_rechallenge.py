# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""A listing whose score jury failed can be challenged again (review S1),
judged by the real NoxJury. The jury id is taken from its subject, so a
settlement that opened every score jury on the listing id could open only
one: after a failed jury the score could never be challenged again. Each
score challenge now opens its own jury, one at a time per listing."""

from types import SimpleNamespace

import boa
import pytest
from eth_abi import encode
from eth_utils import keccak

from conftest import fund
from jury_kit import DAY, mine_with_hashes, vote_all
from market import JURY_FEE, SEAT, Operator, build
from mix_kit import draw as mix_draw

PAYOUT = boa.env.generate_address("spayout")


@pytest.fixture
def m(token, team):
    m = build(token, team)
    m.ops = [Operator(m, f"sj{i}") for i in range(9)]
    m.court = SimpleNamespace(jury=m.jury, machines=[(o.machine, o.address) for o in m.ops])
    return m


def jury_id(m, lid, n):
    subject = keccak(encode(["bytes32", "uint256"], [lid, n]))
    return keccak(encode(["bytes32", "uint256", "address", "uint8", "bytes32", "uint8"],
                         [keccak(b"NONOS.nox.jury.v1"), boa.env.evm.patch.chain_id,
                          m.jury.address, 3, subject, 0]))


def fail(m, jid):
    """Two rounds with one reveal each: the jury fails."""
    for _ in range(2):
        mine_with_hashes(6)
        mix_draw(m.jury, jid)
        vote_all(m.court, jid, [1] * 5, reveal={0})
        boa.env.time_travel(seconds=2 * DAY)
        m.jury.resolve(jid)


def test_a_listing_whose_score_jury_failed_is_challenged_again(m):
    seller = m.ops[0]
    lst = seller.listing(1, 10**18, PAYOUT)
    lid = seller.list(m, lst[:6] + (keccak(b"score claim"),) + lst[7:])
    challenger = boa.env.generate_address("schallenger")
    fund(m.token, m.s, challenger, 3 * (SEAT + JURY_FEE))
    for n in range(2):
        with boa.env.prank(challenger):
            jid = m.s.challengeScore(lid)
        fail(m, jid)
        assert m.s.listingOf(lid)[2], "a failed jury leaves the listing as it was"
    assert m.s.scoreChallenges(lid) == 2
    assert jid == jury_id(m, lid, 1), "challenge n opens on keccak256(abi_encode(lid, n))"


def test_a_second_score_challenge_waits_for_the_open_one(m):
    seller = m.ops[0]
    lst = seller.listing(1, 10**18, PAYOUT)
    lid = seller.list(m, lst[:6] + (keccak(b"score claim"),) + lst[7:])
    challenger = boa.env.generate_address("schallenger")
    fund(m.token, m.s, challenger, 2 * (SEAT + JURY_FEE))
    with boa.env.prank(challenger):
        m.s.challengeScore(lid)
        with boa.reverts("challenge open"):
            m.s.challengeScore(lid)
    assert m.s.scoreChallenges(lid) == 1
