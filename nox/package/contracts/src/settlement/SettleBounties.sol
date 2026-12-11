// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {SettleBountyClose} from "./SettleBountyClose.sol";
import {Ids} from "../lib/Ids.sol";
import {NoxFlow} from "../lib/NoxFlow.sol";
import {Statements} from "../lib/Statements.sol";

/// @notice Bounties: a reward behind a hidden test vault. Bonded machines
/// claim before the deadline; the poster then opens the vault and a jury of
/// five re-runs the tests on every claim. The earliest passing claim wins.
abstract contract SettleBounties is SettleBountyClose {
    function post(bytes32 vaultCommit, uint256 reward, uint64 claimEnd, uint64 revealEnd)
        external
        nonReentrant
        whenNotPaused
        returns (bytes32 bountyId)
    {
        require(bond.juryReady(), "too few machines");
        if (claimEnd <= block.timestamp || revealEnd < claimEnd + 1 days) {
            revert BadWindows();
        }
        if (reward == 0) revert NoxFlow.ZeroAmount();
        bountyId = Ids.bounty(address(this), msg.sender, postNonce[msg.sender]++);
        Bounty storage b = bounties[bountyId];
        b.poster = msg.sender;
        b.claimEnd = claimEnd;
        b.revealEnd = revealEnd;
        b.state = BountyState.Open;
        b.vaultCommit = vaultCommit;
        b.reward = reward;
        b.juryFee = juryFee;
        b.claimLock = bond.seatLock();
        _hold(reward + b.juryFee);
        NoxFlow.pull(nox, msg.sender, reward + b.juryFee);
        emit BountyPosted(bountyId, msg.sender, reward, claimEnd, revealEnd);
    }

    function claimBounty(bytes32 bountyId, Statements.Statement calldata s, bytes calldata sig)
        external
        whenNotPaused
    {
        Bounty storage b = bounties[bountyId];
        if (b.state != BountyState.Open) revert WrongState();
        if (block.timestamp >= b.claimEnd) revert TooLate();
        if (b.claims == MAX_CLAIMS) revert TooManyClaims();
        for (uint256 i; i < b.claims; ++i) {
            if (b.claimants[i] == s.machineId) revert AlreadyClaimed();
        }
        _checkStatement(s, sig, Statements.CLAIM, bountyId, s.body);
        bond.lock(s.machineId, b.claimLock);
        b.claimants[b.claims] = s.machineId;
        emit BountyClaimed(bountyId, s.machineId, b.claims++, s.body);
    }

    function openVault(bytes32 bountyId, bytes32 vaultHash, bytes32 vaultKey)
        external
        nonReentrant
    {
        Bounty storage b = bounties[bountyId];
        if (msg.sender != b.poster) revert NotPoster();
        if (b.state != BountyState.Open) revert WrongState();
        if (block.timestamp < b.claimEnd) revert TooEarly();
        if (block.timestamp >= b.revealEnd) revert TooLate();
        if (Ids.vault(bountyId, vaultHash, vaultKey) != b.vaultCommit) revert VaultMismatch();
        emit VaultOpened(bountyId, vaultHash, vaultKey);
        if (b.claims == 0) return _closeBounty(bountyId, b, b.poster, BOUNTY_VOID, bytes32(0));
        b.state = BountyState.Judging;
        bytes32[] memory exclude = new bytes32[](b.claims);
        for (uint256 i; i < b.claims; ++i) {
            exclude[i] = b.claimants[i];
        }
        bytes32 juryId = jury.open(SUBJECT_BOUNTY, bountyId, exclude);
        disputes[juryId] = Dispute(SUBJECT_BOUNTY, bountyId, b.poster, b.juryFee, 0);
    }

    function bountyOf(bytes32 bountyId) external view returns (Bounty memory) {
        return bounties[bountyId];
    }

    function _bountyVerdict(
        bytes32 juryId,
        Dispute storage d,
        uint256 outcome,
        bool failed,
        address[] calldata winners
    ) internal override {
        // Read before the delete: `d` points at the record it clears.
        bytes32 bountyId = d.subjectId;
        Bounty storage b = bounties[bountyId];
        delete disputes[juryId];
        if (failed) return _closeBounty(bountyId, b, b.poster, BOUNTY_VOID, bytes32(0));
        _payJurors(b.juryFee, winners);
        b.juryFee = 0;
        for (uint256 i; i < b.claims; ++i) {
            if ((outcome >> i) & 1 != 0) {
                bytes32 winner = b.claimants[i];
                _releaseClaims(b);
                b.state = BountyState.Closed;
                _settle(bountyId, b.reward, bond.ownerOf(winner), address(0));
                emit BountyClosed(bountyId, BOUNTY_WON, winner);
                return;
            }
        }
        _closeBounty(bountyId, b, b.poster, BOUNTY_UNMET, bytes32(0));
    }
}
