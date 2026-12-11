# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title settle_pools
@notice Pull payouts. Credit is withdrawn by its holder to any address.
        Each ended the pools of epoch are shared in proportion to weight; the
        last holder to claim takes the rounding remainder, so a pool pays
        out exactly what it took. A pool that ended with no weight rolls
        into the current epoch on the call of anyone, so no fee is stranded.
"""

import nox_flow
import settle_ledger

uses: nox_flow
uses: settle_ledger

pool_claimed: public(HashMap[uint256, HashMap[uint8, HashMap[address, bool]]])
pool_paid: public(HashMap[uint256, HashMap[uint8, uint256]])
weight_paid: public(HashMap[uint256, HashMap[uint8, uint256]])

# Emitted when an account withdraws its credit.
event CreditWithdrawn:
    account: indexed(address)
    to: indexed(address)
    amount: uint256

# Emitted when an account claims its share of the pool of an epoch.
event PoolClaimed:
    pool: indexed(uint8)
    epoch: indexed(uint256)
    account: indexed(address)
    amount: uint256

# Emitted when an ended pool with no weight rolls into the current epoch.
event PoolRolled:
    pool: indexed(uint8)
    epoch: indexed(uint256)
    into: uint256
    amount: uint256


@internal
@pure
def _known(pool: uint8) -> bool:
    return pool == settle_ledger.POOL_WORK or pool == settle_ledger.POOL_CREATOR


@internal
@view
def _share(pool: uint8, epoch: uint256, account: address) -> uint256:
    if self.pool_claimed[epoch][pool][account]:
        return 0
    total: uint256 = settle_ledger.pool_weight[epoch][pool]
    w: uint256 = settle_ledger.weight_of[epoch][pool][account]
    if w == 0:
        return 0
    pot: uint256 = settle_ledger.pool_pot[epoch][pool]
    if self.weight_paid[epoch][pool] + w == total:
        return pot - self.pool_paid[epoch][pool]
    return pot * w // total


@external
@view
def pool_share(pool: uint8, epoch: uint256, account: address) -> uint256:
    """
    @notice The amount an account can claim from a pool in an epoch. Zero once
            claimed or without weight; the last unpaid weight takes what is
            left of the pot.
    @param pool The pool, 1 for work or 2 for creators.
    @param epoch The epoch.
    @param account The account.
    @return The claimable amount.
    """
    return self._share(pool, epoch, account)


@external
@nonreentrant
def withdraw_credit(to: address):
    """
    @notice Sends all of the credit of the caller to an address.
    @param to The recipient.
    @dev Reverts if to is the zero address, the caller has no credit, or the
         token transfer fails or moves a different amount.
    """
    assert to != empty(address), "zero address"
    amount: uint256 = settle_ledger._debit_all(msg.sender)
    assert amount != 0, "nothing to withdraw"
    nox_flow.send(to, amount)
    log CreditWithdrawn(account=msg.sender, to=to, amount=amount)


@external
@nonreentrant
def claim_pool(pool: uint8, epoch: uint256, to: address):
    """
    @notice Sends the caller share of the pool of an ended epoch to an address and
            marks it claimed.
    @param pool The pool, 1 for work or 2 for creators.
    @param epoch The ended epoch.
    @param to The recipient.
    @dev Reverts if the pool is unknown, the epoch has not ended, to is the zero
         address, or the share is zero.
    """
    assert self._known(pool), "unknown pool"
    assert epoch < settle_ledger._epoch_now(), "epoch not over"
    assert to != empty(address), "zero address"
    amount: uint256 = self._share(pool, epoch, msg.sender)
    assert amount != 0, "nothing to claim"
    self.pool_claimed[epoch][pool][msg.sender] = True
    self.pool_paid[epoch][pool] += amount
    self.weight_paid[epoch][pool] += settle_ledger.weight_of[epoch][pool][msg.sender]
    settle_ledger.pooled -= amount
    nox_flow.send(to, amount)
    log PoolClaimed(pool=pool, epoch=epoch, account=msg.sender, amount=amount)


@external
def roll_pool(pool: uint8, epoch: uint256):
    """
    @notice Moves the pot of an ended epoch pool that has no weight into the
            same pool of the current epoch. Anyone can call it.
    @param pool The pool, 1 for work or 2 for creators.
    @param epoch The ended epoch.
    @dev Reverts if the pool is unknown, the epoch has not ended, the pool has
         weight, or its pot is empty.
    """
    assert self._known(pool), "unknown pool"
    now: uint256 = settle_ledger._epoch_now()
    assert epoch < now, "epoch not over"
    assert settle_ledger.pool_weight[epoch][pool] == 0, "pool has weight"
    amount: uint256 = settle_ledger.pool_pot[epoch][pool]
    assert amount != 0, "nothing to roll"
    settle_ledger.pool_pot[epoch][pool] = 0
    settle_ledger.pool_pot[now][pool] += amount
    log PoolRolled(pool=pool, epoch=epoch, into=now, amount=amount)
