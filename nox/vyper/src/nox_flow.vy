# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title nox_flow
@notice Moving NOX in and out. A pull must arrive whole: a token that
        charges a transfer fee to this contract is refused, and a send must
        leave exactly the amount sent, so the ledger never counts more than
        it holds. A token returning false is refused; one returning nothing
        is accepted. Nothing ever moves zero.
"""

from ethereum.ercs import IERC20

nox: public(immutable(IERC20))


@deploy
def __init__(token: IERC20):
    assert token.address != empty(address), "zero address"
    nox = token


@internal
def pull(src: address, amount: uint256):
    assert amount != 0, "zero amount"
    before: uint256 = staticcall nox.balanceOf(self)
    ok: bool = extcall nox.transferFrom(src, self, amount, default_return_value=True)
    assert ok, "transfer failed"
    assert staticcall nox.balanceOf(self) - before == amount, "fee charged"


@internal
def send(dst: address, amount: uint256):
    assert amount != 0, "zero amount"
    before: uint256 = staticcall nox.balanceOf(self)
    ok: bool = extcall nox.transfer(dst, amount, default_return_value=True)
    assert ok, "transfer failed"
    assert before - staticcall nox.balanceOf(self) == amount, "fee charged"
