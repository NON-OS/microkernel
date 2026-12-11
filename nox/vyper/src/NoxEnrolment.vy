# pragma version 0.4.3
# pragma optimize codesize
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title NoxEnrolment
@notice Attestation keys admitted by a jury of bonded machines, for
        NoxMachineBond to register machines on after the keys fixed at
        deployment. Anyone may ask for a key; five machines drawn by bond
        weight check, off chain with the candidate, that the key lives in a
        TPM whose endorsement certificate chains to a pinned vendor root, and
        a majority admits it for good. No owner, admin, pause, setter or
        upgrade path: the bond, the jury and the fee are fixed here, once.
        Pull payouts only.
"""

from ethereum.ercs import IERC20
import nox_flow
import enrol_state
import enrol_requests
from . import INoxEnrolBond
from . import INoxJuryOpen

initializes: nox_flow
initializes: enrol_state
initializes: enrol_requests[enrol_state := enrol_state, nox_flow := nox_flow]

exports: (
    enrol_requests.request,
    enrol_requests.onVerdict,
    enrol_state.bond,
    enrol_state.jury,
    enrol_state.juryFee,
    enrol_state.held,
    enrol_state.totalCredit,
    enrol_state.credit,
    enrol_state.requestCount,
    enrol_state.leafOfJury,
    enrol_state.admitted,
)

event CreditWithdrawn:
    account: indexed(address)
    to: indexed(address)
    amount: uint256


@deploy
def __init__(bond_: INoxEnrolBond, jury_: INoxJuryOpen, jury_fee: uint256):
    nox_flow.__init__(IERC20(staticcall bond_.nox()))
    enrol_state.__init__(bond_, jury_, jury_fee)


@external
@view
def requestOf(leaf: bytes32) -> enrol_state.Request:
    """
    @notice Returns the pending request of a key, all zero if none.
    @param leaf The key leaf, keccak256(keccak256(abi_encode(tag, ekHash, akX, akY))).
    @return The request.
    """
    return enrol_state.requests[leaf]


@external
@nonreentrant
def withdrawCredit(to: address):
    """
    @notice Sends the whole credit of the caller to `to`.
    @param to The recipient of the NOX.
    @dev Reverts if `to` is the zero address or the caller has no credit.
    """
    assert to != empty(address), "zero address"
    amount: uint256 = enrol_state.credit[msg.sender]
    assert amount != 0, "nothing to withdraw"
    enrol_state.credit[msg.sender] = 0
    enrol_state.totalCredit -= amount
    nox_flow.send(to, amount)
    log CreditWithdrawn(account=msg.sender, to=to, amount=amount)
