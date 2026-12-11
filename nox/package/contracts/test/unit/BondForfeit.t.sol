// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice NoxMachineBond.forfeit, called as the jury calls it (I20).
contract BondForfeitTest is WorkFixture {
    function setUp() public override {
        super.setUp();
        grow(1);
    }

    function test_onlyTheJuryChargesASeat() public {
        bytes32[] memory losers = new bytes32[](1);
        losers[0] = city[0].machineId;
        vm.prank(address(work));
        vm.expectRevert(INoxMachineBondTypes.NotLocker.selector);
        bond.forfeit(losers, 1 ether, new address[](0));
    }

    /// A forfeit takes bond still warming first, so the draw tree never
    /// loses weight it was not given. The seat is taken from what it locked.
    function test_aForfeitTakesWarmingBondFirst() public {
        bytes32 id = city[0].machineId;
        mint(address(this), 50 ether);
        nox.approve(address(bond), 50 ether);
        bond.topUpBond(id, 50 ether);
        uint256 weight = bond.drawWeight();
        vm.prank(address(jury));
        bond.seat(id, 80 ether);
        bytes32[] memory losers = new bytes32[](1);
        losers[0] = id;
        vm.prank(address(jury));
        assertEq(bond.forfeit(losers, 80 ether, new address[](0)), 80 ether);
        assertEq(bond.warming(id), 0);
        assertEq(bond.drawWeight(), weight, "the draw reads the epoch start");
        nextEpoch();
        // Its warmed bond falls below the minimum bond: out of the draw (J2).
        assertEq(bond.drawWeight(), weight - MIN_BOND);
    }

    /// A seat the free bond cannot cover is owed; forfeiting it leaves debt,
    /// taken from the next bond that frees (review J1).
    function test_aSeatOwedBecomesDebtAndIsTakenWhenBondFrees() public {
        bytes32 id = city[0].machineId;
        uint256 free = bond.freeBond(id);
        vm.prank(address(work));
        bond.lock(id, free);
        vm.prank(address(jury));
        bond.seat(id, 80 ether);
        (uint256 owed,) = bond.owingOf(id);
        assertEq(owed, 80 ether);
        bytes32[] memory losers = new bytes32[](1);
        losers[0] = id;
        vm.prank(address(jury));
        assertEq(bond.forfeit(losers, 80 ether, new address[](0)), 0);
        (uint256 owed2, uint256 debt) = bond.owingOf(id);
        assertEq(owed2, 0);
        assertEq(debt, 80 ether);
        uint256 before = bond.machineOf(id).bond;
        vm.prank(address(work));
        bond.unlock(id, free);
        (, debt) = bond.owingOf(id);
        assertEq(debt, 0);
        assertEq(bond.machineOf(id).bond, before - 80 ether);
    }

    /// A slashed juror has nothing left to forfeit, and charging it is a
    /// no-op rather than a revert that would stall the verdict.
    function test_aSlashedJurorGivesNothing() public {
        bytes32 id = city[0].machineId;
        vm.prank(address(work));
        bond.slashFor(id, makeAddr("prover"));
        bytes32[] memory losers = new bytes32[](1);
        losers[0] = id;
        vm.prank(address(jury));
        assertEq(bond.forfeit(losers, 1 ether, new address[](0)), 0);
    }
}
