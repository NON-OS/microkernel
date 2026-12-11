# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test token only: an ERC-20 with open minting, and an optional
        transfer fee to exercise the settlement refusal of fee tokens, and a
        negative rebase to exercise the bond solvency check. As the final
        $NOX (OpenZeppelin ERC20), a transfer to address zero is refused
        and `burn` lowers the total supply.
        Never deployed.
"""

balanceOf: public(HashMap[address, uint256])
allowance: public(HashMap[address, HashMap[address, uint256]])
totalSupply: public(uint256)
decimals: public(constant(uint8)) = 18
fee_divisor: public(uint256)


@deploy
def __init__(fee_divisor_: uint256):
    self.fee_divisor = fee_divisor_


@external
def mint(to: address, amount: uint256):
    self.balanceOf[to] += amount
    self.totalSupply += amount


@external
def rebase_down(who: address, amount: uint256):
    """A balance lowered with no transfer, as a rebasing token may."""
    self.balanceOf[who] -= amount
    self.totalSupply -= amount


@external
def approve(spender: address, amount: uint256) -> bool:
    self.allowance[msg.sender][spender] = amount
    return True


@external
def burn(amount: uint256):
    self.balanceOf[msg.sender] -= amount
    self.totalSupply -= amount


@internal
def _move(src: address, dst: address, amount: uint256):
    assert dst != empty(address), "invalid receiver"
    self.balanceOf[src] -= amount
    burn: uint256 = 0
    if self.fee_divisor != 0:
        burn = amount // self.fee_divisor
    self.balanceOf[dst] += amount - burn
    self.totalSupply -= burn


@external
def transfer(dst: address, amount: uint256) -> bool:
    self._move(msg.sender, dst, amount)
    return True


@external
def transferFrom(src: address, dst: address, amount: uint256) -> bool:
    self.allowance[src][msg.sender] -= amount
    self._move(src, dst, amount)
    return True
