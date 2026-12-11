# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title Challenging a claimed release digest
@notice The challenger pays the jury fee and the stake; a jury of five
        bonded machines, none of them an attester of the digest, rebuilds the
        release. If the digest reproduces, the stake goes to its attesters'
        owners; if not, the stake comes back and every attester still bonded
        is slashed, half its bond to the challenger. The jurors who voted
        with the outcome share the fee. A jury that fails refunds both.
"""

uses: (registry_state, nox_flow)
import registry_state
import nox_flow

# Emitted when a claimed digest is challenged and its jury opens.
event Challenged:
    claimId: indexed(bytes32)
    challenger: indexed(address)
    juryId: bytes32

# Emitted when the jury finds that the digest reproduces.
event Upheld:
    claimId: indexed(bytes32)

# Emitted when the jury finds that the digest does not reproduce.
event Refuted:
    claimId: indexed(bytes32)

# Emitted when the jury fails and the challenger is refunded.
event ChallengeFailed:
    claimId: indexed(bytes32)

# Emitted for each attester of a refuted digest that still had bond to slash.
event AttesterSlashed:
    claimId: indexed(bytes32)
    machineId: indexed(bytes32)
    amount: uint256

# Emitted for each attester of a refuted digest that had no bond left.
event AttesterGone:
    claimId: indexed(bytes32)
    machineId: indexed(bytes32)


@external
@nonreentrant
def challenge(anchorId: bytes32, digest: bytes32) -> bytes32:
    """
    @notice Challenges an open claim. Opens a jury panel that excludes the
            digest attesters and pulls the jury fee and the stake from the
            caller.
    @param anchorId The anchor id.
    @param digest The challenged digest.
    @return The jury panel id.
    @dev Reverts if the claim is not open, it has no attesters, the jury does
         not open a panel, or the fee and stake cannot be pulled from the
         caller, or too few machines have draw weight (review J2).
    """
    assert staticcall registry_state.bond.juryReady(), "too few machines"
    cid: bytes32 = registry_state._claim_id(anchorId, digest)
    c: registry_state.Claim = registry_state.claims[cid]
    assert c.state == registry_state.OPEN, "wrong claim state"
    assert len(c.attesters) != 0, "no attesters"
    fee: uint256 = registry_state.juryFee
    s: uint256 = registry_state.stake
    # One jury at a time per claim: an open one leaves the claim CHALLENGED,
    # which the state check above refuses.
    n: uint256 = registry_state.challenges[cid]
    assert n < registry_state.MAX_CHALLENGES, "too many challenges"
    registry_state.challenges[cid] = n + 1
    # Every write the jury id does not decide comes before the call to the
    # jury (checks, effects, interactions).
    registry_state.claims[cid].counted = (len(c.attesters) >= registry_state.QUORUM
                                          and block.timestamp >= convert(registry_state.windowEnd[cid], uint256))
    registry_state.claims[cid].state = registry_state.CHALLENGED
    registry_state.claims[cid].challenger = msg.sender
    registry_state.claims[cid].fee = fee
    registry_state.claims[cid].stake = s
    registry_state.held += fee + s
    jid: bytes32 = extcall registry_state.jury.open(registry_state.SUBJECT_RELEASE,
                                                    keccak256(abi_encode(cid, n)), c.attesters)
    registry_state.claims[cid].juryId = jid
    registry_state.claimOfJury[jid] = cid
    if fee + s != 0:
        nox_flow.pull(msg.sender, fee + s)
    log Challenged(claimId=cid, challenger=msg.sender, juryId=jid)
    return jid


@external
@nonreentrant
def onVerdict(juryId: bytes32, outcome: uint256, failed: bool, winners: DynArray[address, 5]):
    """
    @notice Applies the jury verdict to a challenged claim. A failed jury
            reopens the claim, credits the stake back to the challenger and
            burns the fee. Otherwise the fee is split among `winners`; if the
            digest reproduces, the claim is upheld and the stake is split among
            the attesters' owners; if not, the claim is refuted, the stake is
            credited back and every attester still bonded is slashed for the
            challenger. Split remainders are burned.
    @param juryId The jury panel id.
    @param outcome The verdict bits; REPRODUCES set means the digest reproduces.
    @param failed True if the jury failed to reach a verdict.
    @param winners The owners of the jurors who voted with the outcome.
    @dev Reverts if the caller is not the jury or `juryId` belongs to no
         pending challenge.
    """
    assert msg.sender == registry_state.jury.address, "not jury"
    cid: bytes32 = registry_state.claimOfJury[juryId]
    assert cid != empty(bytes32), "unknown jury"
    registry_state.claimOfJury[juryId] = empty(bytes32)
    c: registry_state.Claim = registry_state.claims[cid]
    registry_state.claims[cid].counted = False
    if failed:
        # The stake goes back; the fee is burned, so a challenge always costs
        # its fee (review R1). A failed jury has no voters to pay, and the
        # fee goes to no address.
        registry_state.claims[cid].state = registry_state.OPEN
        registry_state.held -= c.fee + c.stake
        registry_state._credit(c.challenger, c.stake)
        if c.fee != 0:
            nox_flow.burn(c.fee)
            log registry_state.FeeBurned(claimId=cid, amount=c.fee)
        log ChallengeFailed(claimId=cid)
        return
    w: DynArray[address, registry_state.MAX_ATTESTERS] = []
    for a: address in winners:
        w.append(a)
    self._burn_rest(cid, registry_state._split(c.fee, w))
    if outcome & registry_state.REPRODUCES != 0:
        registry_state.claims[cid].state = registry_state.UPHELD
        owners: DynArray[address, registry_state.MAX_ATTESTERS] = []
        for m: bytes32 in c.attesters:
            owners.append(staticcall registry_state.bond.ownerOf(m))
        self._burn_rest(cid, registry_state._split(c.stake, owners))
        log Upheld(claimId=cid)
        return
    registry_state.claims[cid].state = registry_state.REFUTED
    registry_state.held -= c.stake
    registry_state._credit(c.challenger, c.stake)
    log Refuted(claimId=cid)
    for m: bytes32 in c.attesters:
        # A machine already slashed or gone has no bond left to take; it is
        # named, and the verdict stands.
        if (staticcall registry_state.bond.machineOf(m)).bond != 0:
            amount: uint256 = extcall registry_state.bond.slashFor(m, c.challenger)
            log AttesterSlashed(claimId=cid, machineId=m, amount=amount)
        else:
            log AttesterGone(claimId=cid, machineId=m)


@internal
def _burn_rest(cid: bytes32, rest: uint256):
    """Burns the remainder of a split; no address receives it (review T1)."""
    if rest != 0:
        nox_flow.burn(rest)
        log registry_state.RemainderBurned(claimId=cid, amount=rest)
