// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {INoxReleaseRegistry as R} from "../../src/interfaces/INoxReleaseRegistry.sol";
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {RegistryFixture} from "../helpers/RegistryFixture.sol";

/// @notice RELEASE-REGISTRY.md R6 to R11: a challenged digest, rebuilt by a
/// jury none of its attesters sits on, and what each verdict pays.
contract RegistryChallengesTest is RegistryFixture {
    uint256 internal constant ABSENT = type(uint256).max;

    function _challengeBad() private returns (bytes32 juryId) {
        attestBy(0, BAD);
        attestBy(1, BAD);
        attestBy(2, BAD);
        vm.prank(challenger);
        juryId = registry.challenge(anchorId, BAD);
    }

    function test_aChallengePullsFeeAndStakeAndNoAttesterJudgesIt() public {
        uint256 before = nox.balanceOf(challenger);
        bytes32 juryId = _challengeBad();
        assertEq(before - nox.balanceOf(challenger), JURY_FEE + ANCHOR_STAKE);
        assertEq(registry.held(), JURY_FEE + ANCHOR_STAKE);
        assertEq(jury.clientOf(juryId), address(registry));
        vm.roll(block.number + 6);
        jury.draw(juryId);
        INoxJury.Panel memory p = jury.panelOf(juryId);
        for (uint256 i; i < 5; ++i) {
            for (uint256 a; a < 3; ++a) {
                assertTrue(p.jurors[i] != city[a].machineId, "an attester on its own jury");
            }
        }
        assertTrue(registrySheet());
    }

    function test_aRefutedDigestSlashesEveryAttesterAndRefundsTheStake() public {
        bytes32 juryId = _challengeBad();
        judge(juryId, all(0));
        R.Claim memory c = registry.claimOf(claimId(BAD));
        assertEq(uint8(c.state), uint8(R.ClaimState.Refuted));
        for (uint256 a; a < 3; ++a) {
            INoxMachineBondTypes.Machine memory m = bond.machineOf(city[a].machineId);
            assertEq(uint8(m.status), uint8(INoxMachineBondTypes.Status.Slashed));
        }
        assertEq(registry.credit(challenger), ANCHOR_STAKE);
        assertEq(bond.credit(challenger), 3 * (MIN_BOND / 2), "half of each bond to the challenger");
        INoxJury.Panel memory p = jury.panelOf(juryId);
        assertEq(registry.credit(bond.ownerOf(p.jurors[0])), JURY_FEE / 5);
        vm.expectRevert(abi.encodeWithSelector(R.WrongClaimState.selector, R.ClaimState.Refuted));
        attestBy(3, BAD);
        assertTrue(registrySheet());
    }

    function test_anUpheldDigestPaysTheStakeToItsAttesters() public {
        bytes32 juryId = _challengeBad();
        judge(juryId, [uint256(1), 1, 1, 0, 0]);
        assertEq(uint8(registry.claimOf(claimId(BAD)).state), uint8(R.ClaimState.Upheld));
        assertTrue(registry.reproduced(anchorId, BAD), "a jury upheld it");
        for (uint256 a; a < 3; ++a) {
            assertEq(registry.credit(city[a].owner), ANCHOR_STAKE / 3);
        }
        // The division's remainders, of the stake and of the fee, go to the treasury.
        uint256 dust = ANCHOR_STAKE - 3 * (ANCHOR_STAKE / 3) + JURY_FEE - 3 * (JURY_FEE / 3);
        assertEq(registry.credit(treasury), dust);
        INoxJury.Panel memory p = jury.panelOf(juryId);
        assertEq(registry.credit(bond.ownerOf(p.jurors[0])), JURY_FEE / 3);
        assertEq(registry.credit(bond.ownerOf(p.jurors[4])), 0, "a minority juror is unpaid");
        vm.expectRevert(abi.encodeWithSelector(R.WrongClaimState.selector, R.ClaimState.Upheld));
        vm.prank(challenger);
        registry.challenge(anchorId, BAD);
        assertTrue(registrySheet());
    }

    function test_aFailedJuryRefundsTheChallengeAndReopensTheClaim() public {
        bytes32 juryId = _challengeBad();
        judge(juryId, [uint256(1), 1, ABSENT, ABSENT, ABSENT]);
        judge(juryId, [uint256(0), ABSENT, ABSENT, ABSENT, ABSENT]);
        assertEq(uint8(registry.claimOf(claimId(BAD)).state), uint8(R.ClaimState.Open));
        assertEq(registry.credit(challenger), JURY_FEE + ANCHOR_STAKE);
        assertEq(registry.held(), 0);
        assertTrue(registrySheet());
    }

    function test_locksStayWhileChallengedAndCreditLeavesOnlyByPull() public {
        _challengeBad();
        vm.warp(vm.getBlockTimestamp() + 7 days);
        vm.expectRevert(abi.encodeWithSelector(R.WrongClaimState.selector, R.ClaimState.Challenged));
        registry.releaseLock(anchorId, city[0].machineId);
        vm.expectRevert(R.NotJury.selector);
        registry.onVerdict(bytes32(0), 0, false, new address[](0));
        vm.expectRevert(R.NothingToWithdraw.selector);
        registry.withdrawCredit(challenger);
    }

    function test_aChallengeNeedsAnOpenClaimWithAttesters() public {
        vm.expectRevert(abi.encodeWithSelector(R.WrongClaimState.selector, R.ClaimState.None));
        registry.challenge(anchorId, BAD);
    }

    function test_creditIsWithdrawnWhole() public {
        judge(_challengeBad(), all(0));
        uint256 before = nox.balanceOf(challenger);
        vm.prank(challenger);
        registry.withdrawCredit(challenger);
        assertEq(nox.balanceOf(challenger) - before, ANCHOR_STAKE);
        assertEq(registry.credit(challenger), 0);
        assertTrue(registrySheet());
    }
}
