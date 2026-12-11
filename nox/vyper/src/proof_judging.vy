# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title proof_judging
@notice Judging a proof bounty after its reveal window. With nothing
        revealed, the poster is credited the reward and the fee. Otherwise
        a jury of five bonded machines, none of them a claimant, checks
        every revealed claim; bit i of the verdict is claim i passing. The
        jurors who voted with the outcome share the fee; the earliest
        revealed claim whose bit is set wins the reward; with none, the
        reward returns to the poster; a failed jury returns reward and fee.
        A sealed-tests bounty whose first panel was never sealed, or whose
        verdict sets SEAL_FAILED_BIT, shares the reward among the revealed
        claimants instead (a default). Every branch credits or burns
        exactly the reward and the fee (Bounty.lean `payout`,
        `payout_whole`): what the model sends to its sink, the remainder of
        a share and the fee of a failed jury on an unsealed bounty, is
        burned (review T1).
"""

uses: (proof_state, nox_flow)
import proof_state
import nox_flow

# Emitted when NOX of a bounty that pays no one is burned (review T1).
event Burned:
    bountyId: indexed(bytes32)
    amount: uint256

# Emitted when the jury of a bounty opens.
event Judging:
    bountyId: indexed(bytes32)
    juryId: bytes32

# Emitted when the proof of a claim wins the reward.
event Won:
    bountyId: indexed(bytes32)
    machineId: indexed(bytes32)
    proofHash: bytes32

# Emitted when a bounty closes with its reward back to the poster: reason 1
# nothing revealed, 2 no claim passed, 3 the jury failed.
event Unmet:
    bountyId: indexed(bytes32)
    reason: uint8

# Emitted when a sealed-tests bounty defaults to its revealed claimants.
event Defaulted:
    bountyId: indexed(bytes32)
    paidClaims: uint8


@external
@nonreentrant
def judge(bountyId: bytes32) -> bytes32:
    """
    @notice Judges an open bounty from its reveal deadline. With nothing
            revealed it closes and credits the poster the reward and the
            fee; otherwise it opens a jury that excludes every claimant.
            Anyone may call it.
    @param bountyId The bounty.
    @return The jury id, or zero when nothing was revealed.
    @dev Reverts if the bounty is not open, the reveal deadline has not
         passed, or the jury does not open a panel.
    """
    b: proof_state.Bounty = proof_state.bounties[bountyId]
    assert b.state == proof_state.OPEN, "wrong state"
    assert block.timestamp >= convert(b.revealEnd, uint256), "too early"
    if b.revealed == 0:
        proof_state._close(bountyId, b.poster, b.reward + b.juryFee)
        log Unmet(bountyId=bountyId, reason=proof_state.UNMET_NO_PROOF)
        return empty(bytes32)
    exclude: DynArray[bytes32, 9] = []
    for i: uint256 in range(8):
        if i == convert(b.claims, uint256):
            break
        exclude.append(b.claimants[i])
    jid: bytes32 = extcall proof_state.jury.open(proof_state.SUBJECT_PROOF, bountyId, exclude)
    proof_state.bounties[bountyId].state = proof_state.JUDGING
    proof_state.bounties[bountyId].juryId = jid
    proof_state.bountyOfJury[jid] = bountyId
    log Judging(bountyId=bountyId, juryId=jid)
    return jid


@internal
def _default(bid: bytes32, b: proof_state.Bounty):
    owners: DynArray[address, 8] = []
    for i: uint256 in range(8):
        if i == convert(b.claims, uint256):
            break
        if convert(b.revealed, uint256) & (1 << i) != 0:
            owners.append(staticcall proof_state.bond.ownerOf(b.claimants[i]))
    self._burn(bid, proof_state._share(bid, b.reward, owners))
    proof_state._close(bid, empty(address), 0)
    log Defaulted(bountyId=bid, paidClaims=convert(len(owners), uint8))


@external
@nonreentrant
def onVerdict(juryId: bytes32, outcome: uint256, failed: bool, winners: DynArray[address, 5]):
    """
    @notice Applies the final verdict of the jury to a judging bounty and closes
            it, crediting exactly its reward and fee.
    @param juryId The first panel id.
    @param outcome The verdict bits; bit i is claim i passing.
    @param failed True if the jury failed to reach a verdict.
    @param winners The owners of the jurors who voted with the outcome.
    @dev Reverts if the caller is not the jury or `juryId` belongs to no
         judging bounty.
    """
    assert msg.sender == proof_state.jury.address, "not jury"
    bid: bytes32 = proof_state.bountyOfJury[juryId]
    assert bid != empty(bytes32), "unknown jury"
    proof_state.bountyOfJury[juryId] = empty(bytes32)
    b: proof_state.Bounty = proof_state.bounties[bid]
    unsealed: bool = b.sealedTests and proof_state.sealOf[juryId] == empty(bytes32)
    if failed and unsealed:
        proof_state.held -= b.juryFee
        self._burn(bid, b.juryFee)
        self._default(bid, b)
        return
    if failed:
        proof_state._close(bid, b.poster, b.reward + b.juryFee)
        log Unmet(bountyId=bid, reason=proof_state.UNMET_JURY_FAILED)
        return
    w: DynArray[address, 8] = []
    for a: address in winners:
        w.append(a)
    self._burn(bid, proof_state._share(bid, b.juryFee, w))
    if unsealed or (b.sealedTests and (outcome >> convert(proof_state.SEAL_FAILED_BIT, uint256)) & 1 != 0):
        self._default(bid, b)
        return
    for i: uint256 in range(8):
        if i == convert(b.claims, uint256):
            break
        if convert(b.revealed, uint256) & (1 << i) != 0 and (outcome >> i) & 1 != 0:
            winner: bytes32 = b.claimants[i]
            proof_state._close(bid, staticcall proof_state.bond.ownerOf(winner), b.reward)
            log Won(bountyId=bid, machineId=winner, proofHash=b.proofs[i])
            return
    proof_state._close(bid, b.poster, b.reward)
    log Unmet(bountyId=bid, reason=proof_state.UNMET_NONE_PASSED)


@internal
def _burn(bid: bytes32, amount: uint256):
    """Burns NOX no address receives (review T1)."""
    if amount != 0:
        nox_flow.burn(amount)
        log Burned(bountyId=bid, amount=amount)
