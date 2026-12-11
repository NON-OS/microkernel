# pragma version 0.4.3
# pragma optimize codesize
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title NoxTpmChallenge
@notice Machines join NoxMachineBond with no list and no founders; this
        contract keeps them honest. Anyone may pay a fee to have five
        machines, drawn by bond weight, check that a machine runs in a
        genuine TPM; one that does not, or does not answer, loses half its
        bond to the challenger and is slashed out. Once a day anyone may
        audit a machine the chain draws, at no fee. No owner, admin, pause,
        setter or upgrade path: the bond, the jury and the fee are fixed
        here, once. Pull payouts only.
"""

from ethereum.ercs import IERC20
import nox_flow
import tpm_state
import tpm_challenges
import tpm_audit
from . import INoxTpmBond
from . import INoxJuryOpen

initializes: nox_flow
initializes: tpm_state
initializes: tpm_challenges[tpm_state := tpm_state, nox_flow := nox_flow]
initializes: tpm_audit[tpm_state := tpm_state, tpm_challenges := tpm_challenges]

exports: (
    tpm_challenges.challenge,
    tpm_challenges.onVerdict,
    tpm_audit.audit,
    tpm_audit.audited,
    tpm_audit.AUDIT_EPOCH,
    tpm_state.bond,
    tpm_state.jury,
    tpm_state.juryFee,
    tpm_state.held,
    tpm_state.totalCredit,
    tpm_state.credit,
    tpm_state.challengeCount,
    tpm_state.machineOfJury,
)

event CreditWithdrawn:
    account: indexed(address)
    to: indexed(address)
    amount: uint256


@deploy
def __init__(bond_: INoxTpmBond, jury_: INoxJuryOpen, jury_fee: uint256):
    nox_flow.__init__(IERC20(staticcall bond_.nox()))
    tpm_state.__init__(bond_, jury_, jury_fee)


@external
@view
def challengeOf(machineId: bytes32) -> tpm_state.Challenge:
    """
    @notice Returns the open challenge of a machine, all zero if none.
    @param machineId The machine id.
    @return The challenge.
    """
    return tpm_state.challenges[machineId]


@external
@nonreentrant
def withdrawCredit(to: address):
    """
    @notice Sends the whole credit of the caller to `to`.
    @param to The recipient of the NOX.
    @dev Reverts if `to` is the zero address or the caller has no credit.
    """
    assert to != empty(address), "zero address"
    amount: uint256 = tpm_state.credit[msg.sender]
    assert amount != 0, "nothing to withdraw"
    tpm_state.credit[msg.sender] = 0
    tpm_state.totalCredit -= amount
    nox_flow.send(to, amount)
    log CreditWithdrawn(account=msg.sender, to=to, amount=amount)
