// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Guarded} from "../../src/common/Guarded.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice I17 and GOVERNANCE.md: every parameter changes only from the
/// timelock, and only the timelock lifts a pause, on every guarded contract.
contract AdminParametersTest is WorkFixture {
    address internal stranger = makeAddr("stranger");

    function _guarded() private view returns (Guarded[4] memory) {
        return [Guarded(address(bond)), Guarded(address(work)), Guarded(registry), Guarded(proofs)];
    }

    function test_onlyTheTimelockSetsTheSettlementsFees() public {
        address[2] memory others = [guardian, stranger];
        for (uint256 i; i < 2; ++i) {
            vm.startPrank(others[i]);
            vm.expectRevert(Guarded.NotTimelock.selector);
            work.setJuryFee(1 ether);
            vm.expectRevert(Guarded.NotTimelock.selector);
            work.setFeeBps(100);
            vm.expectRevert(Guarded.NotTimelock.selector);
            work.setCap(1 ether);
            vm.stopPrank();
        }
        vm.startPrank(timelock);
        work.setJuryFee(7 ether);
        work.setFeeBps(1000);
        work.setCap(1 ether);
        vm.stopPrank();
        assertEq(work.juryFee(), 7 ether);
        assertEq(work.feeBps(), 1000);
        assertEq(work.cap(), 1 ether);
    }

    function test_onlyTheTimelockSetsTheRegistryAndProofFees() public {
        vm.startPrank(guardian);
        vm.expectRevert(Guarded.NotTimelock.selector);
        registry.setFees(1 ether, 2 ether);
        vm.expectRevert(Guarded.NotTimelock.selector);
        proofs.setJuryFee(1 ether);
        vm.stopPrank();
        vm.startPrank(timelock);
        registry.setFees(3 ether, 4 ether);
        proofs.setJuryFee(5 ether);
        vm.stopPrank();
        assertEq(registry.juryFee(), 3 ether);
        assertEq(registry.stake(), 4 ether);
        assertEq(proofs.juryFee(), 5 ether);
    }

    function test_theGuardianPausesEveryContractAndOnlyTheTimelockUnpauses() public {
        Guarded[4] memory gs = _guarded();
        for (uint256 i; i < 4; ++i) {
            vm.prank(stranger);
            vm.expectRevert(Guarded.NotGuardian.selector);
            gs[i].pause();
            vm.prank(guardian);
            gs[i].pause();
            assertTrue(gs[i].paused());
            vm.prank(guardian);
            vm.expectRevert(Guarded.NotTimelock.selector);
            gs[i].unpause();
            vm.prank(timelock);
            gs[i].unpause();
            assertFalse(gs[i].paused());
        }
    }
}
