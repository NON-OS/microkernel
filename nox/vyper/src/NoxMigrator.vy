# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The one-way migration from the old NOX to NOX v2
@notice Holds the whole supply of NOX v2 from its deployment. Anyone sends it
        old NOX and receives exactly as much v2 as old NOX arrived: if the
        old token charges a fee, the fee is not released. The old NOX stays
        here forever; there is no path that sends it out, and no owner,
        pause or setter. The Safe of the old token can pause or blacklist the old
        token, which can only delay a migration, never touch v2.
        formal/Formal/Nox/Token.lean: v2 supply never changes, and the v2
        released never exceeds the old NOX locked.
"""

from ethereum.ercs import IERC20

event Exchanged:
    account: indexed(address)
    sent: uint256
    released: uint256

old: public(immutable(IERC20))
new: public(immutable(IERC20))
released: public(uint256)


@deploy
def __init__(old_: IERC20, new_: IERC20):
    assert old_.address != empty(address) and new_.address != empty(address), "zero address"
    assert old_.address != new_.address, "same token"
    # Paired with the v2 whose whole supply was created to this address.
    assert staticcall new_.balanceOf(self) == staticcall new_.totalSupply(), "not the holder"
    old = old_
    new = new_


@external
@nonreentrant
def exchange(amount: uint256) -> uint256:
    """Take `amount` old NOX from the caller; release to the caller exactly
    the old NOX that arrived, as v2. Returns what was released."""
    assert amount != 0, "zero amount"
    before: uint256 = staticcall old.balanceOf(self)
    assert extcall old.transferFrom(msg.sender, self, amount, default_return_value=True), "transfer failed"
    arrived: uint256 = staticcall old.balanceOf(self) - before
    assert arrived != 0, "nothing arrived"
    self.released += arrived
    assert extcall new.transfer(msg.sender, arrived, default_return_value=True), "transfer failed"
    log Exchanged(account=msg.sender, sent=amount, released=arrived)
    return arrived
