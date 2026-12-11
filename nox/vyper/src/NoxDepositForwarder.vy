# pragma version 0.4.3
# pragma optimize codesize
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title NoxDepositForwarder
@notice The code behind the deposit address of every order. NoxChunkEscrow
        deploys an EIP-1167 clone of this contract by CREATE2 with the
        order id as salt, so a buyer can send NOX to the address before
        the clone exists. The clone does one thing: on the escrow call it
        lets the escrow pull an amount of a token from it, which the escrow
        then does through nox_flow.vy. It holds no state, moves nothing by
        itself and has no owner, admin, setter or upgrade path; the escrow
        is fixed at construction.
        Specification: formal/Formal/Nox/Forwarder.lean.
"""

from ethereum.ercs import IERC20

escrow: public(immutable(address))  # paired: the escrow whose deposit addresses run this code


@deploy
def __init__(escrow_: address):
    assert escrow_ != empty(address), "zero address"
    escrow = escrow_


@external
@nonreentrant
def allow(token: IERC20, amount: uint256):
    """
    @notice Lets the escrow pull exactly `amount` of `token` from this
            address, replacing any earlier allowance.
    @param token The token the escrow pulls.
    @param amount The allowance the escrow gets.
    @dev Reverts if the caller is not the escrow or the token refuses the
         approval.
    """
    assert msg.sender == escrow, "not escrow"
    ok: bool = extcall token.approve(escrow, amount, default_return_value=True)
    assert ok, "approve failed"
