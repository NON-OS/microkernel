# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Differential fuzzing of disputes, bounties and juries: the Vyper
settlement and NoxJury against the Solidity reference pair (fee fixed at
10%), on the same fuzzed votes by seat and the same reveals.

The two juries draw different machines, since each draw seed binds the
the address of the jury, so jurors' identities and credits are not compared.
The fee split differs by design (formal/Formal/Nox/Fee.lean) and is left
out. Everything the parties see is compared: the verdict, every party
credit, the order, listing and bounty states, the bond of the losing machine,
and held funds."""

import boa
import pytest
from eth_abi import encode
from eth_utils import keccak
from hypothesis import HealthCheck, event, given, settings, strategies as st

import reference
from conftest import fund, load
from jury_kit import DAY, commit, mine_with_hashes
from market import JURY_FEE, RELEASE, SEAT, Operator, build
from mix_kit import draw as mix_draw

pytestmark = reference.gate()
TAG_VAULT = keccak(b"NONOS.nox.vault.v1")
BUYER = boa.env.generate_address("xbuyer")
PAYOUT = boa.env.generate_address("xpayout")
POSTER = boa.env.generate_address("xposter")
CHALLENGER = boa.env.generate_address("xchallenger")


def judge(m, ops, jid, votes, revealed):
    """Draws, votes by seat and resolves, redrawing once without quorum."""
    by_machine = {o.machine: o.address for o in ops}
    for _ in range(2):
        if m.jury.panelOf(jid)[2] != 1:
            break
        mine_with_hashes(6)
        mix_draw(m.jury, jid)
        if m.jury.panelOf(jid)[2] != 2:
            break
        jurors = list(m.jury.panelOf(jid)[10])
        salts = [keccak(bytes([i])) for i in range(5)]
        for i, j in enumerate(jurors):
            with boa.env.prank(by_machine[j]):
                m.jury.commitVote(jid, j, commit(jid, j, votes[i], salts[i]))
        boa.env.time_travel(seconds=2 * DAY)
        for i, j in enumerate(jurors):
            if i in revealed:
                with boa.env.prank(by_machine[j]):
                    m.jury.revealVote(jid, j, votes[i], salts[i])
        boa.env.time_travel(seconds=2 * DAY)
        m.jury.resolve(jid)
    if m.jury.decisionOf(jid)[0] == 1:
        boa.env.time_travel(seconds=2 * DAY)
        m.jury.finalize(jid)


def jury_id(m, kind, subject):
    return keccak(encode(["bytes32", "uint256", "address", "uint8", "bytes32", "uint8"],
                         [keccak(b"NONOS.nox.jury.v1"), boa.env.evm.patch.chain_id,
                          m.jury.address, kind, subject, 0]))


def contest(m, ops, votes, revealed):
    seller = ops[0]
    price = 10**19
    lid = seller.list(m, seller.listing(3, price, PAYOUT))
    fund(m.token, m.s, BUYER, price + JURY_FEE)
    with boa.env.prank(BUYER):
        oid = m.s.buyEscrowed(lid, price)
        m.s.contest(oid)
    judge(m, ops, jury_id(m, 2, oid), votes, revealed)
    return {"order": m.s.orderOf(oid)[3], "buyer": m.s.credit(BUYER),
            "payout": m.s.credit(PAYOUT), "bond": m.bond.machineOf(seller.machine)[9],
            "listing": tuple(m.s.listingOf(lid))[2:], "held": m.s.held()}


def score(m, ops, votes, revealed):
    seller = ops[0]
    lst = seller.listing(1, 10**18, PAYOUT)
    lid = seller.list(m, lst[:6] + (keccak(b"claim"),) + lst[7:])
    fund(m.token, m.s, CHALLENGER, SEAT + JURY_FEE)
    with boa.env.prank(CHALLENGER):
        m.s.challengeScore(lid)
    judge(m, ops, score_jury(m, lid, 0), votes, revealed)
    return {"challenger": m.s.credit(CHALLENGER), "payout": m.s.credit(PAYOUT),
            "bond": m.bond.machineOf(seller.machine)[9],
            "listing": tuple(m.s.listingOf(lid))[2:], "held": m.s.held()}


def score_jury(m, lid, n):
    """Score challenge n of a listing opens its jury on keccak256(abi_encode(
    lid, n)) on both sides (review S1)."""
    return jury_id(m, 3, keccak(encode(["bytes32", "uint256"], [lid, n])))


def rescore(m, ops, votes, revealed):
    """A score jury that fails, a second challenge of the same listing, and
    its verdict (review S1): without the per-listing counter on either side
    the second challenge is refused there and the two sides part."""
    seller = ops[0]
    lst = seller.listing(1, 10**18, PAYOUT)
    lid = seller.list(m, lst[:6] + (keccak(b"claim"),) + lst[7:])
    fund(m.token, m.s, CHALLENGER, 2 * (SEAT + JURY_FEE))
    with boa.env.prank(CHALLENGER):
        m.s.challengeScore(lid)
    judge(m, ops, score_jury(m, lid, 0), [1] * 5, set())
    failed = m.jury.panelOf(score_jury(m, lid, 0))[2]
    assert failed == 4, "the first score jury failed"
    with boa.env.prank(CHALLENGER):
        m.s.challengeScore(lid)
    judge(m, ops, score_jury(m, lid, 1), votes, revealed)
    return {"first": failed, "challenges": m.s.scoreChallenges(lid),
            "challenger": m.s.credit(CHALLENGER), "payout": m.s.credit(PAYOUT),
            "bond": m.bond.machineOf(seller.machine)[9],
            "listing": tuple(m.s.listingOf(lid))[2:], "held": m.s.held()}


def bounty(m, ops, votes, revealed):
    reward = 10**20 + 7
    vh, vk = keccak(b"tests"), keccak(b"key")
    bid = keccak(encode(["bytes32", "uint256", "address", "address", "uint256"],
                        [keccak(b"NONOS.nox.bounty.v1"), boa.env.evm.patch.chain_id,
                         m.s.address, POSTER, 0]))
    fund(m.token, m.s, POSTER, reward + JURY_FEE)
    now = boa.env.evm.patch.timestamp
    with boa.env.prank(POSTER):
        m.s.post(keccak(encode(["bytes32"] * 4, [TAG_VAULT, bid, vh, vk])), reward,
                 now + DAY, now + 3 * DAY)
    for op in ops[:2]:
        st, sig = op.statement(4, bid, keccak(op.address.encode()))
        m.s.claimBounty(bid, st, sig)
    boa.env.time_travel(seconds=DAY)
    with boa.env.prank(POSTER):
        m.s.openVault(bid, vh, vk)
    judge(m, ops, jury_id(m, 1, bid), votes, revealed)
    return {"poster": m.s.credit(POSTER), "a": m.s.credit(ops[0].address),
            "b": m.s.credit(ops[1].address), "state": m.s.bountyOf(bid)[3],
            "locks": [m.bond.machineOf(o.machine)[10] for o in ops[:2]], "held": m.s.held()}


def pair(token):
    team = boa.env.generate_address("xteam")
    v = build(token, team)
    r = reference.build_reference_court(token, team, JURY_FEE)
    ops = [Operator(v, f"xj{i}") for i in range(9)]
    for o in ops:
        r.bond.enrol(o.machine, o.address, RELEASE, 100 * SEAT)
    return v, r, ops


# Random votes rarely form a majority, so half the draws seat three to five
# equal votes and reveal them all; the rest stay fully random.
majority = st.builds(lambda v, k, noise: [v] * k + noise[: 5 - k], st.integers(0, 3),
                     st.integers(3, 5), st.lists(st.integers(0, 3), min_size=2, max_size=2))
votes_st = st.one_of(majority, st.lists(st.integers(0, 3), min_size=5, max_size=5))
revealed_st = st.one_of(st.just({0, 1, 2, 3, 4}), st.sets(st.integers(0, 4), max_size=5))


@settings(max_examples=80, deadline=None,
          suppress_health_check=[HealthCheck.function_scoped_fixture])
@given(kind=st.sampled_from(["contest", "score", "rescore", "bounty"]), votes=votes_st,
       revealed=revealed_st)
def test_same_outcome_for_every_party(kind, votes, revealed):
    token = load("token.vy", 0)
    v, r, ops = pair(token)
    run = {"contest": contest, "score": score, "rescore": rescore, "bounty": bounty}[kind]
    got = run(v, ops, votes, revealed)
    assert got == run(r, ops, votes, revealed)
    event(f"{kind}: " + ", ".join(f"{k}={'set' if got[k] else 'zero'}"
                                    for k in sorted(got) if k not in ("listing", "locks")))


def test_a_second_score_challenge_after_a_failed_jury_matches():
    """The fixed case of `rescore`, so that dropping the per-listing counter
    on either side fails here whatever the fuzzing draws."""
    token = load("token.vy", 0)
    v, r, ops = pair(token)
    got = rescore(v, ops, [1] * 5, {0, 1, 2, 3, 4})
    assert got["challenges"] == 2
    assert got == rescore(r, ops, [1] * 5, {0, 1, 2, 3, 4})
