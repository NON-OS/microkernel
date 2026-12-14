# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The edges of src/settle_listings.vy: the bounds on kind and price
model, each statement field alone wrong, and the open count a lost score
challenge leaves on its listing."""

from types import SimpleNamespace

import boa
import pytest
from eth_abi import encode
from eth_utils import keccak

from conftest import fund
from market import JURY_FEE, LISTING_T, SEAT, TAG_LISTING, Operator, build
from test_disputes import PAYOUT, judge, jury_id


@pytest.fixture
def m(token, team):
    m = build(token, team)
    m.ops = [Operator(m, f"dj{i}") for i in range(9)]
    m.court = SimpleNamespace(jury=m.jury, machines=[(o.machine, o.address) for o in m.ops])
    return m


def with_kind(listing, kind, model):
    return (kind, model) + listing[2:]


@pytest.mark.parametrize("kind,model", [(0, 1), (5, 1), (1, 4)])
def test_a_kind_or_price_model_out_of_range_is_refused(m, kind, model):
    op = m.ops[0]
    with boa.reverts("bad listing"):
        op.list(m, with_kind(op.listing(1, 10**18, PAYOUT), kind, model))


def test_the_last_kind_and_price_model_are_taken(m):
    op = m.ops[0]
    lid = op.list(m, with_kind(op.listing(1, 10**18, PAYOUT), 4, 3))
    assert m.s.listingOf(lid)[1][:2] == (4, 3)


@pytest.mark.parametrize("field", ["kind", "subject", "body"])
def test_each_statement_field_alone_wrong_is_refused(m, field):
    op = m.ops[0]
    lst = op.listing(1, 10**18, PAYOUT)
    lid = keccak(encode(["bytes32", "uint256", "address", "bytes32", "bytes32", "bytes32"],
                        [TAG_LISTING, boa.env.evm.patch.chain_id, m.s.address, op.machine,
                         lst[5], lst[8]]))
    body = keccak(encode(LISTING_T, list(lst)))
    st, sig = op.statement(2 if field == "kind" else 1,
                           b"\x09" * 32 if field == "subject" else lid,
                           b"\x09" * 32 if field == "body" else body)
    with boa.reverts("bad statement"):
        m.s.list(lst, st, sig)


def test_a_lost_score_challenge_leaves_nothing_open(m):
    seller = m.ops[0]
    lst = seller.listing(1, 10**18, PAYOUT)
    lid = seller.list(m, lst[:6] + (keccak(b"score claim"),) + lst[7:])
    challenger = boa.env.generate_address("challenger")
    fund(m.token, m.s, challenger, SEAT + JURY_FEE)
    with boa.env.prank(challenger):
        m.s.challengeScore(lid)
    assert m.s.listingOf(lid)[4] == 1
    judge(m, jury_id(m, 3, keccak(encode(["bytes32", "uint256"], [lid, 0]))), [0] * 5)
    e = m.s.listingOf(lid)
    assert (e[2], e[3], e[4]) == (False, False, 0)
