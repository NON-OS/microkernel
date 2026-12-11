# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test harness only: the slash-share accounting over machines held
        here, with every bond change harvested and rebased as the bond
        contract does. `held` counts the tokens that entered and have not
        left; `burned` what a slash with no active bond burned (review T1).
        The test mints the token the harness holds. Never deployed.
"""

from ethereum.ercs import IERC20
import nox_flow
import bond_reward

initializes: nox_flow
initializes: bond_reward[nox_flow := nox_flow]
exports: (bond_reward.reserved, bond_reward.undistributed, bond_reward.credit,
          bond_reward.totalActiveBond)

burned: public(uint256)

struct M:
    bond: uint256
    debt: uint256
    active: bool

machines: public(HashMap[address, M])
totalBonded: public(uint256)
held: public(uint256)


@deploy
def __init__(token: IERC20):
    nox_flow.__init__(token)


@internal
def _touch(who: address):
    m: M = self.machines[who]
    bond_reward._harvest(who, m.bond, m.debt, m.active)


@internal
def _rebase(who: address):
    m: M = self.machines[who]
    self.machines[who].debt = bond_reward._debt(m.bond, m.active)


@external
def join(who: address, amount: uint256):
    self._touch(who)
    m: M = self.machines[who]
    if not m.active:
        self.machines[who].active = True
    self.machines[who].bond = m.bond + amount
    bond_reward.totalActiveBond += amount
    self.totalBonded += amount
    self.held += amount
    self._rebase(who)


@external
def leave(who: address):
    """Exit then withdraw: the bond becomes the credit of the owner."""
    m: M = self.machines[who]
    assert m.active, "inactive"
    self._touch(who)
    bond_reward.totalActiveBond -= m.bond
    self.totalBonded -= m.bond
    bond_reward._credit(who, m.bond)
    self.machines[who] = empty(M)


@external
def slash(who: address, prover: address):
    m: M = self.machines[who]
    assert m.active, "inactive"
    self._touch(who)
    bond_reward.totalActiveBond -= m.bond
    self.totalBonded -= m.bond
    self.machines[who] = empty(M)
    half: uint256 = m.bond // 2
    bond_reward._credit(prover, half)
    before: uint256 = staticcall nox_flow.nox.balanceOf(self)
    bond_reward._distribute(m.bond - half)
    gone: uint256 = before - staticcall nox_flow.nox.balanceOf(self)
    self.burned += gone
    self.held -= gone


@external
def harvest(who: address):
    self._touch(who)
    self._rebase(who)


@external
def withdraw(who: address) -> uint256:
    amount: uint256 = bond_reward._take_credit(who)
    self.held -= amount
    return amount


@view
@external
def pending(who: address) -> uint256:
    m: M = self.machines[who]
    return bond_reward._pending(m.bond, m.debt, m.active)
