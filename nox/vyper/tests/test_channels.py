# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Pay-per-use channels (E5): open, top up, settle cumulative vouchers with
the fixed split, skip a replayed voucher, refuse a forged or high-s one,
and refund the rest on close after expiry plus grace."""

import boa
import pytest
from eth_account import Account

import spec
from conftest import fund
from market import Operator, build
from vouchers import high_s, sign, voucher

DAY = 86400
PAYOUT = boa.env.generate_address("ppu_payout")
RECLAIM = boa.env.generate_address("ppu_reclaim")
PAYER = Account.from_key(b"\x11" * 32)
NONE = b"\x00" * 32


@pytest.fixture
def m(token, team):
    return build(token, team)


def open_channel(m, amount, lid=NONE, payee=PAYOUT):
    fund(m.token, m.s, PAYER.address, amount)
    expiry = boa.env.evm.patch.timestamp + 10 * DAY
    with boa.env.prank(PAYER.address):
        cid = m.s.open(payee, lid, amount, expiry, RECLAIM)
    return cid, expiry


def test_settle_split_replay_and_close(m):
    cid, expiry = open_channel(m, 10**21)
    v1 = voucher(cid, PAYER.address, PAYOUT, NONE, 3 * 10**20, expiry)
    v2 = voucher(cid, PAYER.address, PAYOUT, NONE, 5 * 10**20, expiry, seq=1)
    m.s.settle([v1, v2], [sign(PAYER.key, m.s.address, v1), sign(PAYER.key, m.s.address, v2)])
    assert m.s.settled(cid) == 5 * 10**20
    fee, work, creators, team = spec.split(3 * 10**20)
    fee2, work2, creators2, team2 = spec.split(2 * 10**20)
    assert m.s.credit(PAYOUT) == 5 * 10**20 - fee - fee2
    assert m.s.credit(m.team) == team + team2
    m.s.settle([v1], [sign(PAYER.key, m.s.address, v1)])
    assert m.s.settled(cid) == 5 * 10**20
    with boa.reverts("too early"):
        m.s.close(cid)
    boa.env.time_travel(seconds=11 * DAY)
    m.s.close(cid)
    assert m.s.credit(RECLAIM) == 5 * 10**20 and m.s.held() == 0 and m.s.closed(cid)


def test_forged_overdrawn_and_high_s_refused(m):
    cid, expiry = open_channel(m, 10**20)
    v = voucher(cid, PAYER.address, PAYOUT, NONE, 10**19, expiry)
    good = sign(PAYER.key, m.s.address, v)
    with boa.reverts("bad voucher"):
        m.s.settle([v], [sign(b"\x22" * 32, m.s.address, v)])
    with boa.reverts("bad voucher"):
        m.s.settle([v], [high_s(good)])
    over = voucher(cid, PAYER.address, PAYOUT, NONE, 10**20 + 1, expiry)
    with boa.reverts("bad voucher"):
        m.s.settle([over], [sign(PAYER.key, m.s.address, over)])
    with boa.reverts("bad voucher"):
        m.s.settle([v], [])
    m.s.settle([v], [good])
    assert m.s.settled(cid) == 10**19


def test_top_up_and_expiry_rules(m):
    with boa.reverts("bad expiry"):
        with boa.env.prank(PAYER.address):
            m.s.open(PAYOUT, NONE, 1, boa.env.evm.patch.timestamp + DAY, RECLAIM)
    cid, expiry = open_channel(m, 10**18)
    fund(m.token, m.s, PAYER.address, 10**18)
    with boa.env.prank(PAYER.address):
        m.s.topUp(cid, 10**18)
    assert m.s.deposited(cid) == 2 * 10**18 and m.s.held() == 2 * 10**18
    boa.env.time_travel(seconds=10 * DAY)
    with boa.reverts("wrong state"):
        m.s.topUp(cid, 1)


def test_listing_channel_requires_per_use_and_payout(m):
    op = Operator(m, "ppu")
    lid = op.list(m, op.listing(2, 10**15, PAYOUT))
    with boa.reverts("payee mismatch"):
        open_channel(m, 10**18, lid=lid, payee=RECLAIM)
    paid = op.list(m, op.listing(1, 10**15, PAYOUT, salt=b"\x07" * 32))
    with boa.reverts("wrong price model"):
        open_channel(m, 10**18, lid=paid)
    cid, _ = open_channel(m, 10**18, lid=lid)
    assert m.s.channelOf(cid)[6] == lid


@pytest.mark.parametrize("settle_first", [True, False])
@pytest.mark.parametrize("offset", [-1, 0])
def test_last_second_settle_and_close_lose_nothing(m, settle_first, offset):
    """At expiry plus grace minus one second only a settle is valid; from
    expiry plus grace only a close. Whichever lands first in that block,
    every wei deposited ends as credit or pooled fee."""
    deposit = 10**21
    cid, expiry = open_channel(m, deposit)
    v = voucher(cid, PAYER.address, PAYOUT, NONE, 4 * 10**20, expiry)
    sig = sign(PAYER.key, m.s.address, v)
    boa.env.evm.patch.timestamp = expiry + DAY + offset
    order = [lambda: m.s.settle([v], [sig]), lambda: m.s.close(cid)]
    for call in order if settle_first else order[::-1]:
        try:
            call()
        except boa.BoaError:
            pass
    settled = m.s.settled(cid)
    assert settled == (4 * 10**20 if offset == -1 else 0)
    assert m.s.closed(cid) == (offset == 0)
    total = m.s.credit(PAYOUT) + m.s.credit(RECLAIM) + m.s.credit(m.team) + m.s.pooled()
    assert total + m.s.held() == deposit
    assert m.token.balanceOf(m.s.address) == deposit
