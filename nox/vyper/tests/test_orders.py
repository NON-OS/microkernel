# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""NoxWorkSettlement listings and purchases (E5): a signed listing locks
stake, a paid install settles at once with the exact split, an escrowed one
pays on the confirmation of the buyer or after the delivery window, and the stake
is freed once the listing is closed and nothing rests on it."""

import os

import boa
import pytest
from eth_keys import keys
from eth_utils import keccak

import spec
from conftest import HERE, fund, nox_load
from market import SEAT, SRC, Operator, build

PAID, ESCROWED = 1, 3
BUYER = boa.env.generate_address("buyer")
PAYOUT = boa.env.generate_address("payout")


@pytest.fixture
def m(token, team):
    return build(token, team)


@pytest.fixture
def op(m):
    return Operator(m, "op")


def test_pairing_required(token, team):
    bond = nox_load(os.path.join(HERE, "harness", "bond.vy"), PAYOUT, SEAT)
    with boa.reverts("not paired"):
        nox_load(os.path.join(SRC, "NoxWorkSettlement.vy"), token.address, bond.address, PAYOUT,
                 team, 1, 2, 0)


def test_list_locks_stake_and_refuses_bad_statements(m, op):
    lst = op.listing(PAID, 10**18, PAYOUT)
    with boa.reverts("bad statement"):
        op.list(m, lst, attestation=1)
    with boa.reverts("bad statement"):
        op.list(m, lst, key=keys.PrivateKey(keccak(b"stranger")))
    lid = op.list(m, lst)
    assert m.bond.machineOf(op.machine)[10] == SEAT
    with boa.reverts("listing exists"):
        op.list(m, lst)
    small = lst[:7] + (SEAT - 1, b"\x02" * 32)
    with boa.reverts("stake too small"):
        op.list(m, small)
    assert m.s.listingOf(lid)[2] is True


def test_paid_install_settles_exactly(m, op):
    price = 7 * 10**18 + 3
    lid = op.list(m, op.listing(PAID, price, PAYOUT))
    fund(m.token, m.s, BUYER, price)
    with boa.env.prank(BUYER):
        with boa.reverts("price above"):
            m.s.buy(lid, price - 1)
        m.s.buy(lid, price)
    fee, work, creators, team = spec.split(price)
    assert m.s.credit(PAYOUT) == price - fee
    assert m.s.credit(m.team) == team
    assert m.s.pool_pot(0, 1) == work and m.s.pool_pot(0, 2) == creators
    assert m.s.weight_of(0, 2, PAYOUT) == fee
    assert m.token.balanceOf(m.s.address) == price and m.s.held() == 0


def test_escrow_confirm_collect_and_stake_release(m, op):
    price = 10**18
    lid = op.list(m, op.listing(ESCROWED, price, PAYOUT))
    fund(m.token, m.s, BUYER, 2 * price)
    with boa.env.prank(BUYER):
        with boa.reverts("wrong price model"):
            m.s.buy(lid, price)
        o1 = m.s.buyEscrowed(lid, price)
        o2 = m.s.buyEscrowed(lid, price)
    assert m.s.held() == 2 * price
    with boa.reverts("not buyer"):
        m.s.confirm(o1)
    with boa.env.prank(BUYER):
        m.s.confirm(o1)
        with boa.reverts("wrong state"):
            m.s.confirm(o1)
    with boa.env.prank(op.address):
        m.s.delist(lid)
    assert m.bond.machineOf(op.machine)[10] == SEAT
    with boa.reverts("too early"):
        m.s.collect(o2)
    boa.env.time_travel(seconds=3 * 86400)
    m.s.collect(o2)
    assert m.s.held() == 0
    assert m.s.credit(PAYOUT) == 2 * (price - price // 10)
    assert m.bond.machineOf(op.machine)[10] == 0


def test_inactive_machine_cannot_sell(m, op):
    lid = op.list(m, op.listing(PAID, 10**18, PAYOUT))
    m.bond.set_status(op.machine, 2)
    fund(m.token, m.s, BUYER, 10**18)
    with boa.env.prank(BUYER), boa.reverts("machine inactive"):
        m.s.buy(lid, 10**18)


def test_only_operator_delists(m, op):
    lid = op.list(m, op.listing(PAID, 10**18, PAYOUT))
    with boa.reverts("not operator"):
        m.s.delist(lid)
