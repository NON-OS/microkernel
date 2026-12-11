# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title Anchoring a release and attesting a rebuild of it
@notice Anyone anchors a release source and recipe with the digest it
        claims. The operator of a bonded machine attests that the machine rebuilt
        the source to a digest, locking one jury seat worth of bond for
        WINDOW; while that digest is challenged the lock stays, and a
        refuted the lock of digest goes with the slash. A digest counts once a
        jury upheld it, or once QUORUM machines attested it and every one of
        their windows passed unchallenged.
"""

uses: registry_state
import registry_state

event Anchored:
    anchorId: indexed(bytes32)
    publisher: indexed(address)
    sourceHash: bytes32
    recipeDigest: bytes32
    digest: bytes32

event Attested:
    anchorId: indexed(bytes32)
    machineId: indexed(bytes32)
    digest: bytes32
    until: uint64

event LockReleased:
    anchorId: indexed(bytes32)
    machineId: indexed(bytes32)


@external
def publish(sourceHash: bytes32, recipeDigest: bytes32, digest: bytes32) -> bytes32:
    assert digest != empty(bytes32), "zero digest"
    aid: bytes32 = keccak256(abi_encode(registry_state.ANCHOR_TAG, chain.id, self, msg.sender,
                                        sourceHash, recipeDigest))
    assert registry_state.anchors[aid].publishedAt == 0, "already anchored"
    registry_state.anchors[aid] = registry_state.Anchor(
        publisher=msg.sender, sourceHash=sourceHash, recipeDigest=recipeDigest, digest=digest,
        publishedAt=convert(block.timestamp, uint64))
    log Anchored(anchorId=aid, publisher=msg.sender, sourceHash=sourceHash,
                 recipeDigest=recipeDigest, digest=digest)
    return aid


@external
@nonreentrant
def attest(anchorId: bytes32, machineId: bytes32, digest: bytes32):
    assert registry_state.anchors[anchorId].publishedAt != 0, "unknown anchor"
    assert digest != empty(bytes32), "zero digest"
    assert staticcall registry_state.bond.operatorOf(machineId) == msg.sender, "not operator"
    assert registry_state.attestations[anchorId][machineId].until == 0, "already attested"
    cid: bytes32 = registry_state._claim_id(anchorId, digest)
    state: uint8 = registry_state.claims[cid].state
    if state == registry_state.UNCLAIMED:
        registry_state.claims[cid].anchorId = anchorId
        registry_state.claims[cid].digest = digest
        registry_state.claims[cid].state = registry_state.OPEN
    else:
        assert state == registry_state.OPEN or state == registry_state.UPHELD, "wrong claim state"
    assert len(registry_state.claims[cid].attesters) < registry_state.MAX_ATTESTERS, "too many attesters"
    lock: uint256 = staticcall registry_state.bond.seatLock()
    until: uint64 = convert(block.timestamp, uint64) + registry_state.WINDOW
    registry_state.attestations[anchorId][machineId] = registry_state.Attestation(
        digest=digest, until=until, lock=lock, released=False)
    registry_state.claims[cid].attesters.append(machineId)
    if until > registry_state.windowEnd[cid]:
        registry_state.windowEnd[cid] = until
    extcall registry_state.bond.lock(machineId, lock)
    log Attested(anchorId=anchorId, machineId=machineId, digest=digest, until=until)


@external
@nonreentrant
def releaseLock(anchorId: bytes32, machineId: bytes32):
    """Anyone may release the lock of an attester once its window is over and its
    digest is not under challenge."""
    a: registry_state.Attestation = registry_state.attestations[anchorId][machineId]
    assert a.until != 0, "not attested"
    assert not a.released, "already released"
    assert block.timestamp >= convert(a.until, uint256), "still locked"
    state: uint8 = registry_state.claims[registry_state._claim_id(anchorId, a.digest)].state
    assert state != registry_state.CHALLENGED, "wrong claim state"
    registry_state.attestations[anchorId][machineId].released = True
    extcall registry_state.bond.unlock(machineId, a.lock)
    log LockReleased(anchorId=anchorId, machineId=machineId)


@external
@view
def reproduced(anchorId: bytes32, digest: bytes32) -> bool:
    cid: bytes32 = registry_state._claim_id(anchorId, digest)
    c: uint8 = registry_state.claims[cid].state
    if c == registry_state.UPHELD:
        return True
    return (c == registry_state.OPEN
            and len(registry_state.claims[cid].attesters) >= registry_state.QUORUM
            and block.timestamp >= convert(registry_state.windowEnd[cid], uint256))
