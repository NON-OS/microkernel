# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The edges of src/settle_channels.vy: each zero address alone, the open
nonce, the deposit a top up logs, a voucher for the whole deposit, a
replay that logs nothing, a rest of one wei, each voucher field alone
wrong, the unit of a listing, and the batch bound of 64."""

import boa
import pytest
from eth.exceptions import Revert
from eth_abi import encode
from eth_account import Account
from eth_utils import keccak

from conftest import fund
from market import Operator, build
from vouchers import sign, voucher

DAY = 86400
PAYOUT = boa.env.generate_address("ppu_payout")
RECLAIM = boa.env.generate_address("ppu_reclaim")
OTHER = boa.env.generate_address("ppu_other")
PAYER = Account.from_key(b"\x11" * 32)
NONE = b"\x00" * 32
UNIT = b"\x05" * 32
ZERO = "0x" + "00" * 20
VOUCHER_T = "(bytes32,address,address,bytes32,bytes32,uint256,uint64,uint64,bytes32)"


@pytest.fixture
def m(token, team):
    return build(token, team)


def open_channel(m, amount, lid=NONE):
    fund(m.token, m.s, PAYER.address, amount)
    expiry = boa.env.evm.patch.timestamp + 10 * DAY
    with boa.env.prank(PAYER.address):
        cid = m.s.open(PAYOUT, lid, amount, expiry, RECLAIM)
    return cid, expiry


def named(m, name):
    return [x for x in m.s.get_logs() if type(x).__name__ == name]


def signed(m, v):
    return [v], [sign(PAYER.key, m.s.address, v)]


@pytest.mark.parametrize("payee,reclaim", [(ZERO, RECLAIM), (PAYOUT, ZERO)])
def test_either_zero_address_alone_is_refused(m, payee, reclaim):
    expiry = boa.env.evm.patch.timestamp + 10 * DAY
    with boa.env.prank(PAYER.address), boa.reverts("zero address"):
        m.s.open(payee, NONE, 1, expiry, reclaim)


def test_an_open_takes_the_next_nonce_and_a_top_up_logs_the_deposit(m):
    cid, _ = open_channel(m, 10**18)
    assert m.s.openNonce(PAYER.address) == 1
    fund(m.token, m.s, PAYER.address, 7)
    with boa.env.prank(PAYER.address):
        m.s.topUp(cid, 7)
    assert [(x.channelId, x.deposited) for x in named(m, "ChannelToppedUp")] == [(cid, 10**18 + 7)]


def test_a_voucher_for_the_whole_deposit_settles_and_its_replay_logs_nothing(m):
    cid, expiry = open_channel(m, 10**18)
    vs, sigs = signed(m, voucher(cid, PAYER.address, PAYOUT, NONE, 10**18, expiry))
    m.s.settle(vs, sigs)
    assert len(named(m, "ChannelSettled")) == 1
    m.s.settle(vs, sigs)
    assert named(m, "ChannelSettled") == [] and m.s.settled(cid) == 10**18


def test_a_rest_of_one_wei_is_refunded(m):
    cid, expiry = open_channel(m, 10**18)
    m.s.settle(*signed(m, voucher(cid, PAYER.address, PAYOUT, NONE, 10**18 - 1, expiry)))
    boa.env.time_travel(seconds=11 * DAY)
    m.s.close(cid)
    assert m.s.credit(RECLAIM) == 1 and m.s.held() == 0


@pytest.mark.parametrize("field", ["payer", "payee", "listing", "expiry"])
def test_each_voucher_field_alone_wrong_is_refused(m, field):
    cid, expiry = open_channel(m, 10**18)
    payer = OTHER if field == "payer" else PAYER.address
    payee = OTHER if field == "payee" else PAYOUT
    lid = b"\x09" * 32 if field == "listing" else NONE
    expiry = expiry + 1 if field == "expiry" else expiry
    with boa.reverts("bad voucher"):
        m.s.settle(*signed(m, voucher(cid, payer, payee, lid, 1, expiry)))


def test_a_channel_with_no_listing_takes_any_unit(m):
    cid, expiry = open_channel(m, 10**18)
    m.s.settle(*signed(m, voucher(cid, PAYER.address, PAYOUT, NONE, 1, expiry, unit=UNIT)))
    assert m.s.settled(cid) == 1


def test_a_listed_channel_takes_only_the_unit_of_its_listing(m):
    op = Operator(m, "ppu")
    listing = op.listing(2, 10**15, PAYOUT)
    lid = op.list(m, listing[:2] + (UNIT,) + listing[3:])
    cid, expiry = open_channel(m, 10**18, lid=lid)
    with boa.reverts("bad voucher"):
        m.s.settle(*signed(m, voucher(cid, PAYER.address, PAYOUT, lid, 1, expiry)))
    m.s.settle(*signed(m, voucher(cid, PAYER.address, PAYOUT, lid, 1, expiry, unit=UNIT)))
    assert m.s.settled(cid) == 1


def test_a_batch_of_64_is_taken_and_of_65_refused(m):
    cid, expiry = open_channel(m, 10**18)
    vs, sigs = signed(m, voucher(cid, PAYER.address, PAYOUT, NONE, 1, expiry))
    sel = keccak(("settle(" + VOUCHER_T + "[],bytes[])").encode())[:4]

    def call(n):
        data = sel + encode([VOUCHER_T + "[]", "bytes[]"], [vs * n, sigs * n])
        return boa.env.raw_call(m.s.address, data=data)

    call(64)
    assert m.s.settled(cid) == 1
    with pytest.raises(Revert):
        call(65)
