# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title settle_ledger
@notice the money of the settlement. Every NOX the contract holds is credit
        (owed to an address, pulled by it), held (escrowed until it settles
        or is refunded) or pooled (an epoch work and creator pools). Every
        parameter is immutable; the cap on held funds doubles each whole
        year from deployment up to a ceiling, by time alone.
        Specification: formal/Formal/Nox/Ledger.lean, Solvency.lean,
        Privilege.lean.
"""

import fee_split

YEAR: constant(uint256) = 31536000
EPOCH: constant(uint256) = 604800
POOL_WORK: constant(uint8) = 1
POOL_CREATOR: constant(uint8) = 2

team: public(immutable(address))
genesis: public(immutable(uint256))
cap_start: public(immutable(uint256))
cap_ceiling: public(immutable(uint256))

credit: public(HashMap[address, uint256])
total_credit: public(uint256)
held: public(uint256)
pooled: public(uint256)
pool_pot: public(HashMap[uint256, HashMap[uint8, uint256]])
pool_weight: public(HashMap[uint256, HashMap[uint8, uint256]])
weight_of: public(HashMap[uint256, HashMap[uint8, HashMap[address, uint256]]])

# Emitted when a settlement takes a nonzero fee into the pools of the epoch.
event FeeTaken:
    subject: indexed(bytes32)
    fee: uint256
    epoch: uint256


@deploy
def __init__(team_: address, cap_start_: uint256, cap_ceiling_: uint256):
    assert team_ != empty(address), "zero address"
    assert cap_start_ != 0 and cap_start_ <= cap_ceiling_, "bad cap"
    team = team_
    genesis = block.timestamp
    cap_start = cap_start_
    cap_ceiling = cap_ceiling_


@internal
@view
def _cap_at(t: uint256) -> uint256:
    # capAt_eq: min(ceiling, start * 2**d) without overflow. For d >= 256
    # the shift is zero and start >= 1 exceeds it, so the ceiling holds.
    d: uint256 = (t - genesis) // YEAR
    if cap_start <= cap_ceiling >> d:
        return cap_start << d
    return cap_ceiling


@external
@view
def cap() -> uint256:
    """
    @notice The cap on total held funds now: cap_start doubled once per whole
            year since genesis, at most cap_ceiling.
    @return The current cap.
    """
    return self._cap_at(block.timestamp)


@internal
@view
def _epoch_now() -> uint256:
    return (block.timestamp - genesis) // EPOCH


@external
@view
def epoch_now() -> uint256:
    """
    @notice The index of the current one-week epoch, counted from genesis.
    @return The current epoch.
    """
    return self._epoch_now()


@internal
def _credit(to: address, amount: uint256):
    self.credit[to] += amount
    self.total_credit += amount


@internal
def _debit_all(account: address) -> uint256:
    amount: uint256 = self.credit[account]
    self.credit[account] = 0
    self.total_credit -= amount
    return amount


@internal
def _hold(amount: uint256):
    after: uint256 = self.held + amount
    assert after <= self._cap_at(block.timestamp), "over cap"
    self.held = after


@internal
def _refund(to: address, amount: uint256):
    self.held -= amount
    self._credit(to, amount)


@internal
def _weigh(epoch: uint256, pool: uint8, account: address, weight: uint256):
    self.weight_of[epoch][pool][account] += weight
    self.pool_weight[epoch][pool] += weight


@internal
def _settle(subject: bytes32, amount: uint256, payee: address, creator: address, worker: address):
    # settle_pays: the payee gets the payment less the fee, the team its
    # 30%, the pools their 50% and 20%. A paid install weighs its creator
    # and the bonded machine that did the work by the fee it paid.
    self.held -= amount
    p: fee_split.Parts = fee_split.split(amount)
    self._credit(payee, amount - p.fee)
    if p.fee == 0:
        return
    e: uint256 = self._epoch_now()
    self._credit(team, p.team)
    self.pool_pot[e][POOL_CREATOR] += p.creators
    self.pool_pot[e][POOL_WORK] += p.work
    self.pooled += p.creators + p.work
    if creator != empty(address):
        self._weigh(e, POOL_CREATOR, creator, p.fee)
    if worker != empty(address):
        self._weigh(e, POOL_WORK, worker, p.fee)
    log FeeTaken(subject=subject, fee=p.fee, epoch=e)
