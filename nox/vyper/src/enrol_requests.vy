# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title Asking a jury to admit an attestation key
@notice The candidate pays the jury fee and names its endorsement key hash,
        its attestation key and the hash of its endorsement certificate.
        Five bonded machines each check the certificate chain against the
        pinned TPM vendor roots and run TPM2_MakeCredential to the
        endorsement key with the candidate, off chain; a candidate that
        answers with TPM2_ActivateCredential holds the attestation key in
        that TPM. A genuine verdict admits the key for good; the jurors who
        voted with the outcome share the fee either way. A failed jury burns
        the fee, so asking always costs it, and the key may be asked again.
"""

uses: (enrol_state, nox_flow)

import enrol_state
import nox_flow

event Requested:
    leaf: indexed(bytes32)
    candidate: indexed(address)
    juryId: bytes32
    ekHash: bytes32
    akX: bytes32
    akY: bytes32
    ekCertHash: bytes32

event Admitted:
    leaf: indexed(bytes32)

event Refused:
    leaf: indexed(bytes32)

event RequestFailed:
    leaf: indexed(bytes32)
    burned: uint256


@external
@nonreentrant
def request(ekHash: bytes32, akX: bytes32, akY: bytes32, ekCertHash: bytes32) -> bytes32:
    """
    @notice Asks a jury to admit an attestation key, and pulls the jury fee
            from the caller.
    @param ekHash The endorsement key hash, as NoxMachineBond takes it.
    @param akX The x of the P-256 attestation key.
    @param akY The y of the P-256 attestation key.
    @param ekCertHash keccak256 of the DER endorsement certificate the
           jurors check.
    @return The jury panel id.
    @dev Reverts if too few machines can be drawn, the key is admitted or
         has a pending request, or the fee cannot be pulled.
    """
    assert staticcall enrol_state.bond.juryReady(), "too few machines"
    leaf: bytes32 = enrol_state._leaf(ekHash, akX, akY)
    assert not enrol_state.admitted[leaf], "already admitted"
    assert enrol_state.requests[leaf].state == enrol_state.UNASKED, "pending"
    n: uint256 = enrol_state.requestCount[leaf]
    assert n < enrol_state.MAX_REQUESTS, "too many requests"
    enrol_state.requestCount[leaf] = n + 1
    fee: uint256 = enrol_state.juryFee
    # Every write the jury id does not decide comes before the call to the
    # jury (checks, effects, interactions).
    enrol_state.held += fee
    enrol_state.requests[leaf] = enrol_state.Request(
        candidate=msg.sender, fee=fee, juryId=empty(bytes32), ekCertHash=ekCertHash,
        state=enrol_state.PENDING)
    jid: bytes32 = extcall enrol_state.jury.open(enrol_state.SUBJECT_ENROL,
                                                 keccak256(abi_encode(leaf, n)), [])
    enrol_state.requests[leaf].juryId = jid
    enrol_state.leafOfJury[jid] = leaf
    if fee != 0:
        nox_flow.pull(msg.sender, fee)
    log Requested(leaf=leaf, candidate=msg.sender, juryId=jid, ekHash=ekHash, akX=akX, akY=akY,
                  ekCertHash=ekCertHash)
    return jid


@external
@nonreentrant
def onVerdict(juryId: bytes32, outcome: uint256, failed: bool, winners: DynArray[address, 5]):
    """
    @notice Applies the jury verdict to a pending request: GENUINE admits
            the key, anything else refuses it; the fee goes to `winners` and
            its remainder is burned. A failed jury burns the whole fee.
    @param juryId The jury panel id.
    @param outcome The verdict bits; GENUINE set admits the key.
    @param failed True if the jury failed to reach a verdict.
    @param winners The owners of the jurors who voted with the outcome.
    @dev Reverts if the caller is not the jury or `juryId` belongs to no
         pending request.
    """
    assert msg.sender == enrol_state.jury.address, "not jury"
    leaf: bytes32 = enrol_state.leafOfJury[juryId]
    assert leaf != empty(bytes32), "unknown jury"
    enrol_state.leafOfJury[juryId] = empty(bytes32)
    fee: uint256 = enrol_state.requests[leaf].fee
    enrol_state.requests[leaf] = empty(enrol_state.Request)
    rest: uint256 = fee
    if failed:
        enrol_state.held -= fee
    else:
        rest = enrol_state._split(fee, winners)
        if outcome & enrol_state.GENUINE != 0:
            enrol_state.admitted[leaf] = True
            log Admitted(leaf=leaf)
        else:
            log Refused(leaf=leaf)
    if rest != 0:
        nox_flow.burn(rest)
    if failed:
        log RequestFailed(leaf=leaf, burned=rest)
