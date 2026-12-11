// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice The capped draw weight and the jury minimum (J2), on the real
/// count: the mock of the work fixture is cleared.
contract JuryMinimumTest is WorkFixture {
    function setUp() public override {
        super.setUp();
        vm.clearMockedCalls();
        grow(25);
    }

    function test_theMinimumHoldsAtTwentyFiveMachines() public view {
        assertEq(bond.drawCount(), 25);
        assertTrue(bond.juryReady());
        assertTrue(jury.juryReady());
        assertEq(jury.MIN_JURY_MACHINES(), 25);
        assertEq(bond.drawWeight(), 25 * MIN_BOND);
    }

    function test_atTwentyFourNoJuryWorkStarts() public {
        bytes32 id = city[0].machineId;
        vm.prank(city[0].owner);
        bond.requestExit(id);
        assertEq(bond.drawn(id), 0);
        assertEq(bond.drawCount(), 24, "a machine that left counts out at once");
        assertFalse(jury.juryReady());
        nextEpoch();
        assertEq(bond.drawCount(), 24);
        vm.expectRevert(bytes("too few machines"));
        work.buyEscrowed(bytes32(uint256(1)), 1);
        vm.expectRevert(bytes("too few machines"));
        work.challengeScore(bytes32(uint256(1)));
        vm.expectRevert(bytes("too few machines"));
        work.post(bytes32(0), 1, uint64(block.timestamp + 1 days), uint64(block.timestamp + 2 days));
        vm.expectRevert(bytes("too few machines"));
        registry.challenge(bytes32(uint256(1)), bytes32(uint256(2)));
        vm.expectRevert(bytes("too few machines"));
        proofs.post(
            bytes32(0), 1, uint64(block.timestamp + 1 days), uint64(block.timestamp + 3 days)
        );
    }

    function test_aMachineThatCyclesItsWeightCountsOutOnce() public {
        bytes32 id = city[0].machineId;
        uint256 stake = bond.freeBond(id) - bond.seatLock() + 1;
        for (uint256 i = 0; i < 30; ++i) {
            vm.prank(address(work));
            bond.lock(id, stake);
            assertEq(bond.drawn(id), 0);
            vm.prank(address(work));
            bond.unlock(id, stake);
            assertEq(bond.drawn(id), MIN_BOND);
            assertEq(bond.drawCount(), 24, "one machine is one loss an epoch");
        }
        nextEpoch();
        assertEq(bond.drawCount(), 25);
        vm.prank(address(work));
        bond.lock(id, stake);
        assertEq(bond.drawCount(), 24);
    }

    function test_aRevokedReleaseLeavesTheCountMachineByMachineAsPruned() public {
        bytes32 release = bond.machineOf(city[0].machineId).release;
        vm.prank(guardian);
        bond.revokeRelease(release);
        assertEq(bond.drawCount(), 25, "unpruned, a dead release still counts");
        address anyone = makeAddr("pruner");
        vm.prank(anyone);
        bond.prune(city[0].machineId);
        assertEq(bond.drawn(city[0].machineId), 0);
        assertEq(bond.drawCount(), 24);
        for (uint256 i = 1; i < 25; ++i) {
            bond.prune(city[i].machineId);
        }
        assertEq(bond.drawCount(), 0);
        assertFalse(jury.juryReady());
    }

    function test_theWeightIsCappedAtSixMinimumBonds() public {
        bytes32 id = city[1].machineId;
        mint(address(this), 10 * MIN_BOND);
        nox.approve(address(bond), 10 * MIN_BOND);
        bond.topUpBond(id, 10 * MIN_BOND);
        vm.warp(vm.getBlockTimestamp() + bond.WARMUP());
        bond.warm(id);
        assertEq(bond.drawn(id), 6 * MIN_BOND);
        nextEpoch();
        assertEq(bond.drawWeight(), 30 * MIN_BOND);
    }

    function test_aMachineWithoutFreeBondForASeatWeighsNothing() public {
        bytes32 id = city[2].machineId;
        vm.prank(address(work));
        bond.lock(id, MIN_BOND - MIN_BOND / 10);
        assertEq(bond.drawn(id), MIN_BOND, "free bond exactly the seat lock");
        vm.prank(address(work));
        bond.lock(id, 1);
        assertEq(bond.drawn(id), 0);
        nextEpoch();
        assertFalse(bond.juryReady());
        vm.prank(address(work));
        bond.unlock(id, 1);
        assertEq(bond.drawn(id), MIN_BOND);
    }
}
