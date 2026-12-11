# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test harness only: the ledger and pool modules initialised as the
        settlement contract initialises them, with the internal money moves
        callable so tests can drive every path. Never deployed.
"""

from ethereum.ercs import IERC20
import fee_split
import nox_flow
import settle_ledger
import settle_pools

initializes: nox_flow
initializes: settle_ledger
initializes: settle_pools[nox_flow := nox_flow, settle_ledger := settle_ledger]

exports: (
    settle_pools.withdraw_credit,
    settle_pools.claim_pool,
    settle_pools.roll_pool,
    settle_pools.pool_share,
    settle_ledger.cap,
    settle_ledger.epoch_now,
    settle_ledger.credit,
    settle_ledger.total_credit,
    settle_ledger.held,
    settle_ledger.pooled,
    settle_ledger.pool_pot,
    settle_ledger.pool_weight,
    settle_ledger.team,
)


@deploy
def __init__(token: IERC20, team: address, cap_start: uint256, cap_ceiling: uint256):
    nox_flow.__init__(token)
    settle_ledger.__init__(team, cap_start, cap_ceiling)


@external
@pure
def split(amount: uint256) -> fee_split.Parts:
    return fee_split.split(amount)


@external
@view
def cap_at(t: uint256) -> uint256:
    return settle_ledger._cap_at(t)


@external
def hold(amount: uint256):
    settle_ledger._hold(amount)
    nox_flow.pull(msg.sender, amount)


@external
def settle(amount: uint256, payee: address, creator: address, worker: address):
    settle_ledger._settle(empty(bytes32), amount, payee, creator, worker)


@external
def refund(to: address, amount: uint256):
    settle_ledger._refund(to, amount)
