# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title NOX, a plain fixed-supply ERC-20
@notice The whole supply, the total supply of the old token at the snapshot
        block, is created once, at deployment, to one holder (NoxClaim, which
        pays each snapshot holder its balance once), and never again: there is no mint, burn, owner, pause, blacklist, fee or
        upgrade. A transfer moves exactly the amount asked; balances change
        only by transfers. Nothing done to the old token after the snapshot
        reaches this one (formal/Formal/Nox/Token.lean).
"""

from ethereum.ercs import IERC20

implements: IERC20

event Transfer:
    sender: indexed(address)
    receiver: indexed(address)
    value: uint256

event Approval:
    owner: indexed(address)
    spender: indexed(address)
    value: uint256

name: public(immutable(String[32]))
symbol: public(immutable(String[16]))
decimals: public(immutable(uint8))
totalSupply: public(immutable(uint256))
# Below 2^61 units of 1e9 base units: a shielded note whose 1e9-unit value
# is range-checked below 2^61 holds the whole supply, and six such values
# sum below the field modulus (tools/snapshot_root.py refuses the same).
MAX_SUPPLY: public(constant(uint256)) = 2**61 * 10**9

balanceOf: public(HashMap[address, uint256])
allowance: public(HashMap[address, HashMap[address, uint256]])


@deploy
def __init__(name_: String[32], symbol_: String[16], decimals_: uint8, supply: uint256,
             holder: address):
    assert holder != empty(address), "zero address"
    assert supply < MAX_SUPPLY, "supply too large"
    name = name_
    symbol = symbol_
    decimals = decimals_
    totalSupply = supply
    self.balanceOf[holder] = supply
    log Transfer(sender=empty(address), receiver=holder, value=supply)


@internal
def _move(src: address, dst: address, amount: uint256):
    assert dst != empty(address), "zero address"
    self.balanceOf[src] -= amount
    self.balanceOf[dst] += amount
    log Transfer(sender=src, receiver=dst, value=amount)


@external
def transfer(receiver: address, amount: uint256) -> bool:
    self._move(msg.sender, receiver, amount)
    return True


@external
def transferFrom(sender: address, receiver: address, amount: uint256) -> bool:
    allowed: uint256 = self.allowance[sender][msg.sender]
    if allowed != max_value(uint256):
        self.allowance[sender][msg.sender] = allowed - amount
    self._move(sender, receiver, amount)
    return True


@external
def approve(spender: address, amount: uint256) -> bool:
    self.allowance[msg.sender][spender] = amount
    log Approval(owner=msg.sender, spender=spender, value=amount)
    return True
