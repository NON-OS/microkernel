# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The machine bond slash-share accounting
@notice A the share of slashed or forfeited bond is spread over the active bonds
        by an accumulator scaled by ACC. Rounding is the one
        formal/Formal/Nox/Reward.lean proves never owes more than it set
        aside: a distribution sets aside its share rounded up, never above
        the pot; the debt of a machine is its accrual rounded up; a harvest is
        its accrual rounded down, less its debt. So `reserved`, the amount
        set aside and not yet harvested, always covers every pending
        harvest, and `undistributed` carries the remainder to the next
        distribution. With no active bond, the pot is burned (review T1):
        no address receives it.
"""

uses: nox_flow
import nox_flow

ACC: constant(uint256) = 10**18

totalActiveBond: public(uint256)
accRewardPerBond: public(uint256)
undistributed: public(uint256)
reserved: public(uint256)

# Emitted when a pot with no active bond to spread over is burned.
event Burned:
    amount: uint256
credit: public(HashMap[address, uint256])
totalCredit: public(uint256)


@internal
def _credit(to: address, amount: uint256):
    self.credit[to] += amount
    self.totalCredit += amount


@internal
def _take_credit(who: address) -> uint256:
    """All of `who` credit, now owed to no one here."""
    amount: uint256 = self.credit[who]
    self.credit[who] = 0
    self.totalCredit -= amount
    return amount


@internal
@pure
def _ceil_div(x: uint256, d: uint256) -> uint256:
    return (x + d - 1) // d


@internal
@view
def _pending(bond: uint256, debt: uint256, active: bool) -> uint256:
    """What an active machine may harvest: its accrual rounded down, less
    its debt. An inactive machine has nothing pending."""
    if not active:
        return 0
    accrued: uint256 = bond * self.accRewardPerBond // ACC
    if accrued <= debt:
        return 0
    return accrued - debt


@internal
@view
def _debt(bond: uint256, active: bool) -> uint256:
    """The debt of a machine after a harvest: its accrual rounded up."""
    if not active:
        return 0
    return self._ceil_div(bond * self.accRewardPerBond, ACC)


@internal
def _harvest(owner: address, bond: uint256, debt: uint256, active: bool):
    """Move the pending share of a machine to the credit of its owner, out of what
    was set aside (Reward.harvest: it is always there)."""
    due: uint256 = self._pending(bond, debt, active)
    if due != 0:
        self.reserved -= due
        self._credit(owner, due)


@internal
def _distribute(amount: uint256):
    pot: uint256 = amount + self.undistributed
    total: uint256 = self.totalActiveBond
    if total == 0:
        self.undistributed = 0
        if pot != 0:
            nox_flow.burn(pot)
            log Burned(amount=pot)
        return
    per_bond: uint256 = pot * ACC // total
    aside: uint256 = self._ceil_div(per_bond * total, ACC)
    # Reward.ceilDiv_le: per_bond * total <= pot * ACC, so aside <= pot.
    self.accRewardPerBond += per_bond
    self.reserved += aside
    self.undistributed = pot - aside
