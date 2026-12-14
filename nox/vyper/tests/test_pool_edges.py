# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The edges of src/settle_pools.vy and src/nox_flow.vy: a pool share and a
send of one wei, the share of an account once claimed, a pool with a pot
and no weight, and a roll of a pot already rolled."""

import boa

from conftest import EPOCH, fund

A = boa.env.generate_address("payee")
C = boa.env.generate_address("creator")
W1 = boa.env.generate_address("worker1")
BUYER = boa.env.generate_address("buyer")
NOBODY = "0x" + "00" * 20


def settled(token, ledger, amount, worker):
    fund(token, ledger, BUYER, amount)
    with boa.env.prank(BUYER):
        ledger.hold(amount)
    ledger.settle(amount, A, C, worker)
    boa.env.time_travel(seconds=EPOCH)


def test_a_share_of_one_wei_is_claimed_and_sent(token, ledger):
    # A payment of 10 takes a fee of 1 wei: a weight of 1 and a work pot of 1.
    settled(token, ledger, 10, W1)
    assert ledger.pool_weight(0, 1) == 1 and ledger.pool_pot(0, 1) == 1
    assert ledger.pool_share(1, 0, W1) == 1
    with boa.env.prank(W1):
        ledger.claim_pool(1, 0, W1)
    assert token.balanceOf(W1) == 1 and ledger.pooled() == 0


def test_a_claimed_share_is_zero_and_not_claimed_twice(token, ledger):
    settled(token, ledger, 10**18, W1)
    with boa.env.prank(W1):
        ledger.claim_pool(1, 0, W1)
        assert ledger.pool_share(1, 0, W1) == 0
        with boa.reverts("nothing to claim"):
            ledger.claim_pool(1, 0, W1)


def test_a_pot_with_no_weight_is_no_one_share(token, ledger):
    settled(token, ledger, 10**18, NOBODY)
    assert ledger.pool_pot(0, 1) != 0 and ledger.pool_weight(0, 1) == 0
    assert ledger.pool_share(1, 0, W1) == 0
    with boa.env.prank(W1), boa.reverts("nothing to claim"):
        ledger.claim_pool(1, 0, W1)


def test_a_rolled_pot_is_not_rolled_twice(token, ledger):
    settled(token, ledger, 10**18, NOBODY)
    ledger.roll_pool(1, 0)
    with boa.reverts("nothing to roll"):
        ledger.roll_pool(1, 0)
