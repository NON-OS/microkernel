# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The shielded pool gas reserve and payouts
@notice The reserve is ETH accounted apart from shielded value: seeded at
        deployment, raised by the fees of each executed batch, lowered by each
        ERC-4337 prefund. It has no owner and no withdrawal path. A payout
        forwards bounded gas, 2,300 for ETH and TOKEN_GAS for the token; one
        that fails is credited to its recipient, so no recipient can make a
        the execution revert of the batch. Credits are paid out by `take`.
"""

TOKEN_GAS: constant(uint256) = 60000

reserve: public(uint256)
owed: public(HashMap[address, HashMap[address, uint256]])


@internal
def seed(amount: uint256):
    self.reserve += amount


@internal
def draw(amount: uint256):
    """Lowers the reserve by a prefund; refuses one it cannot cover."""
    assert self.reserve >= amount, "reserve"
    self.reserve -= amount


@internal
def pay(asset: address, to: address, amount: uint256):
    """Pays `amount` base units with bounded gas, crediting `to` if refused."""
    if amount == 0:
        return
    ok: bool = False
    res: Bytes[32] = b""
    if asset == empty(address):
        ok = raw_call(to, b"", value=amount, gas=2300, revert_on_failure=False)
    else:
        ok, res = raw_call(
            asset,
            abi_encode(to, amount, method_id=method_id("transfer(address,uint256)")),
            max_outsize=32,
            gas=TOKEN_GAS,
            revert_on_failure=False,
        )
        if ok and len(res) > 0:
            ok = convert(res, bool)
    if not ok:
        self.owed[to][asset] += amount


@internal
def take(to: address, asset: address) -> uint256:
    """Clears a credit and returns it for the caller to send."""
    amount: uint256 = self.owed[to][asset]
    assert amount > 0, "nothing owed"
    self.owed[to][asset] = 0
    return amount
