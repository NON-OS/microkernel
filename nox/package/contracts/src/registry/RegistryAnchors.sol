// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Ids} from "../lib/Ids.sol";
import {RegistryState} from "./RegistryState.sol";

/// @notice Anchoring a release and attesting a rebuild of it. An attester
/// locks one jury seat's worth of bond behind its digest for WINDOW; while
/// its digest is challenged the lock stays, and a refuted digest's lock is
/// gone with the slash.
abstract contract RegistryAnchors is RegistryState {
    function publish(bytes32 sourceHash, bytes32 recipeDigest, bytes32 digest)
        external
        whenNotPaused
        returns (bytes32 anchorId)
    {
        if (digest == bytes32(0)) revert ZeroDigest();
        anchorId = Ids.anchor(address(this), msg.sender, sourceHash, recipeDigest);
        if (anchors[anchorId].publishedAt != 0) revert AlreadyAnchored(anchorId);
        anchors[anchorId] =
            Anchor(msg.sender, sourceHash, recipeDigest, digest, uint64(block.timestamp));
        emit Anchored(anchorId, msg.sender, sourceHash, recipeDigest, digest);
    }

    function attest(bytes32 anchorId, bytes32 machineId, bytes32 digest)
        external
        whenNotPaused
        nonReentrant
    {
        if (anchors[anchorId].publishedAt == 0) revert UnknownAnchor(anchorId);
        if (digest == bytes32(0)) revert ZeroDigest();
        if (bond.operatorOf(machineId) != msg.sender) revert NotOperator();
        Attestation storage a = attestations[anchorId][machineId];
        if (a.until != 0) revert AlreadyAttested(machineId);
        bytes32 claimId = Ids.claim(anchorId, digest);
        Claim storage c = claims[claimId];
        if (c.state == ClaimState.None) {
            (c.anchorId, c.digest, c.state) = (anchorId, digest, ClaimState.Open);
        } else if (c.state != ClaimState.Open && c.state != ClaimState.Upheld) {
            revert WrongClaimState(c.state);
        }
        if (c.attesters.length >= MAX_ATTESTERS) revert TooManyAttesters();
        uint256 lock = bond.seatLock();
        bond.lock(machineId, lock);
        uint64 until = uint64(block.timestamp) + WINDOW;
        attestations[anchorId][machineId] = Attestation(digest, until, lock, false);
        c.attesters.push(machineId);
        if (until > windowEnd[claimId]) windowEnd[claimId] = until;
        emit Attested(anchorId, machineId, digest, until);
    }

    /// @dev Anyone may release an attester's lock once its window is over
    /// and its digest is not under challenge.
    function releaseLock(bytes32 anchorId, bytes32 machineId) external nonReentrant {
        Attestation storage a = attestations[anchorId][machineId];
        if (a.until == 0) revert NotAttested(machineId);
        if (a.released) revert AlreadyReleased(machineId);
        if (block.timestamp < a.until) revert StillLocked(a.until);
        ClaimState s = claims[Ids.claim(anchorId, a.digest)].state;
        if (s == ClaimState.Challenged) revert WrongClaimState(s);
        a.released = true;
        bond.unlock(machineId, a.lock);
        emit LockReleased(anchorId, machineId);
    }

    /// @dev A digest counts once a jury upheld it, or once QUORUM machines
    /// attested it and every one of their windows passed unchallenged.
    function reproduced(bytes32 anchorId, bytes32 digest) external view returns (bool) {
        bytes32 claimId = Ids.claim(anchorId, digest);
        Claim storage c = claims[claimId];
        if (c.state == ClaimState.Upheld) return true;
        return c.state == ClaimState.Open && c.attesters.length >= QUORUM
            && block.timestamp >= windowEnd[claimId];
    }
}
