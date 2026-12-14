# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The edges of src/settle_orders.vy: orders of one wei paid at once,
confirmed and refunded, the state and outcome each step stores or logs,
and the nonce of the next order of a buyer."""

from types import SimpleNamespace

import boa
import pytest
from eth_abi import encode
from eth_utils import keccak

from conftest import fund
from market import Operator, build
from test_disputes import BUYER, PAYOUT, escrow, judge, jury_id

PAID_MODEL, ESCROWED_MODEL = 1, 3
HELD, CONTESTED, PAID, REFUNDED = 1, 2, 3, 4


@pytest.fixture
def m(token, team):
    m = build(token, team)
    m.ops = [Operator(m, f"dj{i}") for i in range(9)]
    m.court = SimpleNamespace(jury=m.jury, machines=[(o.machine, o.address) for o in m.ops])
    return m


def closed(logs):
    return [(x.orderId, x.outcome) for x in logs if type(x).__name__ == "OrderClosed"]


def order_id(m, buyer, lid, nonce):
    return keccak(encode(["bytes32", "uint256", "address", "address", "bytes32", "uint256"],
                         [keccak(b"NONOS.nox.order.v1"), boa.env.evm.patch.chain_id,
                          m.s.address, buyer, lid, nonce]))


def test_a_buy_of_one_wei_settles_and_logs_paid(m):
    lid = m.ops[0].list(m, m.ops[0].listing(PAID_MODEL, 1, PAYOUT))
    fund(m.token, m.s, BUYER, 1)
    with boa.env.prank(BUYER):
        oid = m.s.buy(lid, 1)
    assert closed(m.s.get_logs()) == [(oid, 1)]
    o = m.s.orderOf(oid)
    assert (o[2], o[3], m.s.credit(PAYOUT), m.s.held()) == (0, PAID, 1, 0)


def test_the_next_order_of_a_buyer_takes_the_next_nonce(m):
    lid = m.ops[0].list(m, m.ops[0].listing(PAID_MODEL, 0, PAYOUT))
    with boa.env.prank(BUYER):
        first, second = m.s.buy(lid, 0), m.s.buy(lid, 0)
    assert (first, second) == (order_id(m, BUYER, lid, 0), order_id(m, BUYER, lid, 1))


def test_an_escrowed_order_of_one_wei_is_held_then_paid(m):
    lid = m.ops[0].list(m, m.ops[0].listing(ESCROWED_MODEL, 1, PAYOUT))
    fund(m.token, m.s, BUYER, 1)
    with boa.env.prank(BUYER):
        oid = m.s.buyEscrowed(lid, 1)
        assert m.s.orderOf(oid)[3] == HELD
        m.s.confirm(oid)
    assert (m.s.orderOf(oid)[3], m.s.credit(PAYOUT), m.s.held()) == (PAID, 1, 0)


def test_a_contested_order_of_one_wei_is_refunded_and_logs_it(m):
    _, oid = escrow(m, 1)
    assert m.s.orderOf(oid)[3] == CONTESTED
    judge(m, jury_id(m, 2, oid), [0] * 5)
    assert closed(m.jury.get_logs(include_child_logs=True)) == [(oid, 2)]
    assert (m.s.orderOf(oid)[3], m.s.credit(BUYER), m.s.held()) == (REFUNDED, 1, 0)
