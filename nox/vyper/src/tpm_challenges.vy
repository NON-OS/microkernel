# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title Asking a jury whether a machine runs in a genuine TPM
@notice The challenger pays the jury fee. Five bonded machines, never the
        challenged one, each check off chain that the endorsement
        certificate of the machine chains to a pinned TPM vendor root and
        that the machine answers TPM2_ActivateCredential for a credential
        made with TPM2_MakeCredential to that endorsement key and the name
        of its attestation key. A machine found not genuine, or silent, is
        slashed, half its bond to the challenger. The jurors who voted with
        the outcome share the fee either way; a failed jury burns it.
"""

uses: (tpm_state, nox_flow)

import tpm_state
import nox_flow

event Challenged:
    machineId: indexed(bytes32)
    challenger: indexed(address)
    juryId: bytes32

event Genuine:
    machineId: indexed(bytes32)

event NotGenuine:
    machineId: indexed(bytes32)
    slashed: uint256

event ChallengeFailed:
    machineId: indexed(bytes32)
    burned: uint256


@external
@nonreentrant
def challenge(machineId: bytes32) -> bytes32:
    """
    @notice Asks a jury whether a bonded machine runs in a genuine TPM, and
            pulls the jury fee from the caller.
    @param machineId The machine id.
    @return The jury panel id.
    @dev Reverts if too few machines can be drawn, the machine has no bond,
         it has a challenge open, or the fee cannot be pulled.
    """
    assert staticcall tpm_state.bond.juryReady(), "too few machines"
    assert (staticcall tpm_state.bond.machineOf(machineId)).bond != 0, "no bond"
    assert tpm_state.challenges[machineId].challenger == empty(address), "pending"
    n: uint256 = tpm_state.challengeCount[machineId]
    assert n < tpm_state.MAX_CHALLENGES, "too many challenges"
    tpm_state.challengeCount[machineId] = n + 1
    fee: uint256 = tpm_state.juryFee
    # Every write the jury id does not decide comes before the call to the
    # jury (checks, effects, interactions).
    tpm_state.held += fee
    tpm_state.challenges[machineId] = tpm_state.Challenge(
        challenger=msg.sender, fee=fee, juryId=empty(bytes32))
    jid: bytes32 = extcall tpm_state.jury.open(tpm_state.SUBJECT_TPM,
                                               keccak256(abi_encode(machineId, n)), [machineId])
    tpm_state.challenges[machineId].juryId = jid
    tpm_state.machineOfJury[jid] = machineId
    if fee != 0:
        nox_flow.pull(msg.sender, fee)
    log Challenged(machineId=machineId, challenger=msg.sender, juryId=jid)
    return jid


@external
@nonreentrant
def onVerdict(juryId: bytes32, outcome: uint256, failed: bool, winners: DynArray[address, 5]):
    """
    @notice Applies the jury verdict: GENUINE clears the machine; anything
            else slashes it for the challenger. The fee goes to `winners`
            and its remainder is burned; a failed jury burns the whole fee.
    @param juryId The jury panel id.
    @param outcome The verdict bits; GENUINE set clears the machine.
    @param failed True if the jury failed to reach a verdict.
    @param winners The owners of the jurors who voted with the outcome.
    @dev Reverts if the caller is not the jury or `juryId` belongs to no
         open challenge.
    """
    assert msg.sender == tpm_state.jury.address, "not jury"
    mid: bytes32 = tpm_state.machineOfJury[juryId]
    assert mid != empty(bytes32), "unknown jury"
    tpm_state.machineOfJury[juryId] = empty(bytes32)
    c: tpm_state.Challenge = tpm_state.challenges[mid]
    tpm_state.challenges[mid] = empty(tpm_state.Challenge)
    if failed:
        tpm_state.held -= c.fee
        self._burn(c.fee)
        log ChallengeFailed(machineId=mid, burned=c.fee)
        return
    self._burn(tpm_state._split(c.fee, winners))
    if outcome & tpm_state.GENUINE != 0:
        log Genuine(machineId=mid)
        return
    amount: uint256 = 0
    # A machine already slashed or gone has no bond left; the verdict stands.
    if (staticcall tpm_state.bond.machineOf(mid)).bond != 0:
        amount = extcall tpm_state.bond.slashFor(mid, c.challenger)
    log NotGenuine(machineId=mid, slashed=amount)


@internal
def _burn(amount: uint256):
    """Burns NOX no address receives."""
    if amount != 0:
        nox_flow.burn(amount)
