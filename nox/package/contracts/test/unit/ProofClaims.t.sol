// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Guarded} from "../../src/common/Guarded.sol";
import {INoxProofBounty as P} from "../../src/interfaces/INoxProofBounty.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {ProofFixture} from "../helpers/ProofFixture.sol";

/// @notice PROOF-BOUNTY.md P1 to P6: posting, committing and revealing.
contract ProofClaimsTest is ProofFixture {
    function test_aPostPullsTheRewardAndTheJuryFeeWhole() public view {
        P.Bounty memory b = proofs.bountyOf(bountyId);
        assertEq(b.poster, poster);
        assertEq(b.statement, STATEMENT);
        assertEq(b.reward, REWARD);
        assertEq(proofs.held(), REWARD + JURY_FEE);
        assertEq(nox.balanceOf(poster), 10_000 ether - REWARD - JURY_FEE);
        assertEq(bountyId, Ids.proofBounty(address(proofs), poster, 0));
        assertTrue(proofSheet());
    }

    function test_refusesBadWindowsAndAZeroReward() public {
        vm.startPrank(poster);
        vm.expectRevert(P.BadWindows.selector);
        proofs.post(STATEMENT, 1, t0, t0 + 2 days);
        vm.expectRevert(P.BadWindows.selector);
        proofs.post(STATEMENT, 1, t0 + 1 days, t0 + 2 days - 1);
        vm.expectRevert(P.ZeroReward.selector);
        proofs.post(STATEMENT, 0, t0 + 1 days, t0 + 2 days);
        vm.stopPrank();
    }

    function test_aCommitLocksASeatAndIsTheOperatorsOnce() public {
        uint256 before = bond.machineOf(city[0].machineId).locked;
        commitBy(0);
        assertEq(bond.machineOf(city[0].machineId).locked, before + bond.seatLock());
        vm.expectRevert(abi.encodeWithSelector(P.AlreadyClaimed.selector, city[0].machineId));
        commitBy(0);
        vm.expectRevert(P.NotOperator.selector);
        proofs.commit(bountyId, city[1].machineId, bytes32(0));
    }

    function test_atMostEightClaimsAndNoneAfterTheDeadline() public {
        for (uint256 i; i < 8; ++i) {
            commitBy(i);
        }
        vm.expectRevert(P.TooManyClaims.selector);
        commitBy(8);
        vm.warp(t0 + 3 days);
        vm.expectRevert(P.TooLate.selector);
        proofs.commit(bountyId, city[9].machineId, bytes32(0));
    }

    function test_aRevealMustMatchItsOwnCommitInTheWindow() public {
        commitBy(0);
        commitBy(1);
        vm.expectRevert(P.TooEarly.selector);
        revealBy(0);
        vm.warp(t0 + 3 days);
        revealBy(0);
        vm.expectRevert(abi.encodeWithSelector(P.AlreadyRevealed.selector, city[0].machineId));
        revealBy(0);
        // A proof seen in the open cannot be revealed by another claimant.
        vm.prank(city[1].operator);
        vm.expectRevert(P.CommitMismatch.selector);
        proofs.reveal(bountyId, city[1].machineId, proofOf(0), bytes32(uint256(0)));
        vm.prank(city[2].operator);
        vm.expectRevert(abi.encodeWithSelector(P.NotClaimant.selector, city[2].machineId));
        proofs.reveal(bountyId, city[2].machineId, proofOf(2), bytes32(uint256(2)));
        vm.warp(t0 + 5 days);
        vm.expectRevert(P.TooLate.selector);
        revealBy(1);
    }

    function test_theGuardianPausesPostsAndCommitsButNeverAReveal() public {
        commitBy(0);
        vm.prank(guardian);
        proofs.pause();
        vm.expectRevert(Guarded.IsPaused.selector);
        commitBy(1);
        vm.prank(poster);
        vm.expectRevert(Guarded.IsPaused.selector);
        proofs.post(STATEMENT, 1, t0 + 3 days, t0 + 5 days);
        vm.warp(t0 + 3 days);
        revealBy(0);
        assertEq(proofs.bountyOf(bountyId).revealed, 1);
    }
}
