// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Ids} from "../lib/Ids.sol";
import {NoxFlow} from "../lib/NoxFlow.sol";
import {ProofState} from "./ProofState.sol";

/// @notice Posting a proof bounty and claiming it. A claim is a commitment
/// to a proof's hash before the commit deadline, revealed after it, so a
/// proof seen in the open cannot be claimed by anyone who did not commit
/// to it first. Each claim locks one jury seat's worth of bond until the
/// bounty closes.
abstract contract ProofClaims is ProofState {
    function post(bytes32 statement, uint256 reward, uint64 commitEnd, uint64 revealEnd)
        external
        whenNotPaused
        nonReentrant
        returns (bytes32 bountyId)
    {
        return _post(statement, reward, commitEnd, revealEnd, false);
    }

    /// @dev `vaultCommit` is Ids.vault(bountyId, vaultHash, vaultKey), made
    /// with the id this call returns (Ids.proofBounty of the poster's nonce).
    function postSealed(bytes32 vaultCommit, uint256 reward, uint64 commitEnd, uint64 revealEnd)
        external
        whenNotPaused
        nonReentrant
        returns (bytes32 bountyId)
    {
        return _post(vaultCommit, reward, commitEnd, revealEnd, true);
    }

    function _post(
        bytes32 statement,
        uint256 reward,
        uint64 commitEnd,
        uint64 revealEnd,
        bool sealedTests
    ) private returns (bytes32 bountyId) {
        require(bond.juryReady(), "too few machines");
        if (commitEnd <= block.timestamp || revealEnd < commitEnd + MIN_REVEAL) {
            revert BadWindows();
        }
        if (reward == 0) revert ZeroReward();
        bountyId = Ids.proofBounty(address(this), msg.sender, postNonce[msg.sender]++);
        Bounty storage b = bounties[bountyId];
        (b.poster, b.statement, b.reward, b.juryFee) = (msg.sender, statement, reward, juryFee);
        (b.claimLock, b.commitEnd, b.revealEnd) = (bond.seatLock(), commitEnd, revealEnd);
        (b.state, b.sealedTests) = (State.Open, sealedTests);
        held += reward + b.juryFee;
        NoxFlow.pull(nox, msg.sender, reward + b.juryFee);
        emit Posted(bountyId, msg.sender, statement, reward, commitEnd, revealEnd);
    }

    function commit(bytes32 bountyId, bytes32 machineId, bytes32 commit_)
        external
        whenNotPaused
        nonReentrant
    {
        Bounty storage b = bounties[bountyId];
        if (b.state != State.Open) revert WrongState(b.state);
        if (block.timestamp >= b.commitEnd) revert TooLate();
        if (b.claims == (b.sealedTests ? SEAL_FAILED_BIT : MAX_CLAIMS)) revert TooManyClaims();
        if (bond.operatorOf(machineId) != msg.sender) revert NotOperator();
        for (uint256 i; i < b.claims; ++i) {
            if (b.claimants[i] == machineId) revert AlreadyClaimed(machineId);
        }
        bond.lock(machineId, b.claimLock);
        (b.claimants[b.claims], b.commits[b.claims]) = (machineId, commit_);
        emit Committed(bountyId, machineId, b.claims++, commit_);
    }

    function reveal(bytes32 bountyId, bytes32 machineId, bytes32 proofHash, bytes32 salt) external {
        Bounty storage b = bounties[bountyId];
        if (b.state != State.Open) revert WrongState(b.state);
        if (block.timestamp < b.commitEnd) revert TooEarly();
        if (block.timestamp >= b.revealEnd) revert TooLate();
        if (bond.operatorOf(machineId) != msg.sender) revert NotOperator();
        uint8 i = _index(b, machineId);
        if (b.revealed & (uint8(1) << i) != 0) revert AlreadyRevealed(machineId);
        if (Ids.proofCommit(bountyId, machineId, proofHash, salt) != b.commits[i]) {
            revert CommitMismatch();
        }
        b.proofs[i] = proofHash;
        b.revealed |= uint8(1) << i;
        emit Revealed(bountyId, machineId, i, proofHash);
    }

    function _index(Bounty storage b, bytes32 machineId) private view returns (uint8) {
        for (uint8 i; i < b.claims; ++i) {
            if (b.claimants[i] == machineId) return i;
        }
        revert NotClaimant(machineId);
    }
}
