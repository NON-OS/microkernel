// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {INoxProofBounty as P} from "../../src/interfaces/INoxProofBounty.sol";
import {ProofFixture} from "../helpers/ProofFixture.sol";

/// @notice PROOF-BOUNTY.md P7 to P13: judging, who is paid, and the locks.
contract ProofJudgingTest is ProofFixture {
    uint256 internal constant ABSENT = type(uint256).max;

    /// @dev Claims 0, 1 and 2 commit; 1 and 2 reveal.
    function _judged() private returns (bytes32 juryId) {
        commitBy(0);
        commitBy(1);
        commitBy(2);
        vm.warp(t0 + 3 days);
        revealBy(1);
        revealBy(2);
        vm.warp(t0 + 5 days);
        juryId = proofs.judge(bountyId);
    }

    function test_noJudgingBeforeTheRevealWindowEnds() public {
        vm.expectRevert(P.TooEarly.selector);
        proofs.judge(bountyId);
    }

    function test_noRevealedProofReturnsEverythingToThePoster() public {
        commitBy(0);
        uint256 locked = bond.machineOf(city[0].machineId).locked;
        vm.warp(t0 + 5 days);
        assertEq(proofs.judge(bountyId), bytes32(0));
        assertEq(proofs.credit(poster), REWARD + JURY_FEE);
        assertEq(bond.machineOf(city[0].machineId).locked, locked - bond.seatLock());
        assertEq(uint8(proofs.bountyOf(bountyId).state), uint8(P.State.Closed));
        assertTrue(proofSheet());
    }

    function test_theEarliestRevealedPassingProofWins() public {
        bytes32 juryId = _judged();
        // Bit 0 is set, but claim 0 never revealed; bits 1 and 2 pass.
        judge(juryId, all(7));
        assertEq(proofs.credit(city[1].owner), REWARD);
        assertEq(proofs.credit(city[2].owner), 0);
        INoxJury.Panel memory p = jury.panelOf(juryId);
        for (uint256 i; i < 5; ++i) {
            for (uint256 c; c < 3; ++c) {
                assertTrue(p.jurors[i] != city[c].machineId, "a claimant on its own jury");
            }
        }
        assertEq(proofs.credit(bond.ownerOf(p.jurors[0])), JURY_FEE / 5);
        for (uint256 c; c < 3; ++c) {
            assertEq(bond.machineOf(city[c].machineId).locked, 0, "every claim lock released");
        }
        assertEq(proofs.held(), 0);
        assertTrue(proofSheet());
    }

    function test_noPassingProofReturnsTheRewardAndPaysTheJury() public {
        judge(_judged(), all(1));
        assertEq(proofs.credit(poster), REWARD);
        assertEq(proofs.held(), 0);
        assertTrue(proofSheet());
    }

    function test_aFailedJuryReturnsRewardAndFee() public {
        bytes32 juryId = _judged();
        judge(juryId, [uint256(6), 6, ABSENT, ABSENT, ABSENT]);
        judge(juryId, [uint256(6), ABSENT, ABSENT, ABSENT, ABSENT]);
        assertEq(proofs.credit(poster), REWARD + JURY_FEE);
        assertEq(uint8(proofs.bountyOf(bountyId).state), uint8(P.State.Closed));
        assertTrue(proofSheet());
    }

    function test_onlyTheJuryReportsAndOnlyOnceJudging() public {
        vm.expectRevert(P.NotJury.selector);
        proofs.onVerdict(bytes32(0), 0, false, new address[](0));
        _judged();
        vm.expectRevert(abi.encodeWithSelector(P.WrongState.selector, P.State.Judging));
        proofs.judge(bountyId);
    }

    function test_theWinnerWithdrawsWhole() public {
        judge(_judged(), all(2));
        address owner = city[1].owner;
        vm.prank(owner);
        proofs.withdrawCredit(owner);
        assertEq(nox.balanceOf(owner), REWARD);
        assertEq(proofs.credit(owner), 0);
        assertTrue(proofSheet());
    }
}
