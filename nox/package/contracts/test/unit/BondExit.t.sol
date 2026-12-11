// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {Guarded} from "../../src/common/Guarded.sol";
import {BondFixture} from "../helpers/BondFixture.sol";

contract BondExitTest is BondFixture {
    function test_exitWaitsTwentyOneDaysThenPaysTheOwner() public {
        Rig memory g = registered(MIN_BOND);
        vm.prank(g.owner);
        bond.requestExit(g.machineId);
        assertEq(bond.drawWeight(), 0);
        assertFalse(bond.isActive(g.machineId));
        vm.warp(vm.getBlockTimestamp() + 21 days - 1);
        vm.prank(g.owner);
        vm.expectPartialRevert(INoxMachineBondTypes.ExitPending.selector);
        bond.withdrawBond(g.machineId);
        vm.warp(block.timestamp + 1);
        vm.prank(g.owner);
        bond.withdrawBond(g.machineId);
        address to = makeAddr("cold wallet");
        vm.prank(g.owner);
        bond.withdrawCredit(to);
        assertEq(nox.balanceOf(to), MIN_BOND);
        assertEq(nox.balanceOf(address(bond)), 0);
    }

    function test_lockedBondCannotLeave() public {
        Rig memory g = registered(MIN_BOND);
        vm.prank(settlementAddr);
        bond.lock(g.machineId, 100 ether);
        vm.prank(g.owner);
        bond.requestExit(g.machineId);
        vm.warp(block.timestamp + 21 days);
        vm.prank(g.owner);
        vm.expectRevert(
            abi.encodeWithSelector(INoxMachineBondTypes.StillLocked.selector, 100 ether)
        );
        bond.withdrawBond(g.machineId);
        vm.prank(settlementAddr);
        bond.unlock(g.machineId, 100 ether);
        vm.prank(g.owner);
        bond.withdrawBond(g.machineId);
    }

    function test_locksNeedFreeBondAnActiveMachineAndALocker() public {
        Rig memory g = registered(MIN_BOND);
        vm.expectRevert(INoxMachineBondTypes.NotLocker.selector);
        bond.lock(g.machineId, 1);
        vm.prank(settlementAddr);
        vm.expectRevert(
            abi.encodeWithSelector(
                INoxMachineBondTypes.InsufficientFreeBond.selector, MIN_BOND, MIN_BOND + 1
            )
        );
        bond.lock(g.machineId, MIN_BOND + 1);
        vm.prank(guardian);
        bond.revokeRelease(release);
        vm.prank(settlementAddr);
        vm.expectRevert(
            abi.encodeWithSelector(INoxMachineBondTypes.NotActive.selector, g.machineId)
        );
        bond.lock(g.machineId, 1);
    }

    function test_onlyTheOwnerExits() public {
        Rig memory g = registered(MIN_BOND);
        vm.prank(g.operator);
        vm.expectRevert(INoxMachineBondTypes.NotOwner.selector);
        bond.requestExit(g.machineId);
    }

    /// I19: new bond weighs in the draw only after WARMUP, and a top-up
    /// restarts the wait for all of it still warming.
    function test_onlyTheOwnerOrTheOperatorTopsUp() public {
        Rig memory g = registered(MIN_BOND);
        address stranger = makeAddr("stranger");
        mint(stranger, 1);
        vm.startPrank(stranger);
        nox.approve(address(bond), 1);
        vm.expectRevert(INoxMachineBondTypes.NotOwner.selector);
        bond.topUpBond(g.machineId, 1);
        vm.stopPrank();
        vm.warp(vm.getBlockTimestamp() + 7 days);
        topUp(g, 1);
        assertEq(bond.drawn(g.machineId), MIN_BOND, "bond past its warmup is warmed by the top up");
        assertEq(bond.warming(g.machineId), 1);
    }

    function test_newBondWeighsInTheDrawOnlyAfterItsWarmUp() public {
        uint256 t0 = vm.getBlockTimestamp();
        Rig memory g = registered(MIN_BOND);
        assertEq(bond.drawWeight(), 0);
        assertEq(bond.totalActiveBond(), MIN_BOND, "it shares slashes at once");
        vm.expectRevert(abi.encodeWithSelector(INoxMachineBondTypes.NotWarm.selector, t0 + 7 days));
        bond.warm(g.machineId);
        vm.warp(t0 + 6 days);
        topUp(g, 500 ether);
        assertEq(bond.warming(g.machineId), MIN_BOND + 500 ether);
        vm.warp(t0 + 7 days);
        vm.expectRevert(abi.encodeWithSelector(INoxMachineBondTypes.NotWarm.selector, t0 + 13 days));
        bond.warm(g.machineId);
        vm.warp(t0 + 13 days);
        bond.warm(g.machineId);
        assertEq(bond.drawWeight(), 0, "the draw reads the epoch start");
        nextEpoch();
        assertEq(bond.drawWeight(), MIN_BOND + 500 ether);
        assertEq(bond.totalBonded(), MIN_BOND + 500 ether);
        vm.expectRevert(
            abi.encodeWithSelector(INoxMachineBondTypes.NothingWarming.selector, g.machineId)
        );
        bond.warm(g.machineId);
    }

    function test_anExitTakesOutWarmAndWarmingBondAlike() public {
        Rig memory g = registered(MIN_BOND);
        vm.warp(vm.getBlockTimestamp() + 7 days);
        bond.warm(g.machineId);
        topUp(g, 500 ether);
        vm.prank(g.owner);
        bond.requestExit(g.machineId);
        assertEq(bond.drawWeight(), 0);
        assertEq(bond.totalActiveBond(), 0);
        assertEq(bond.warming(g.machineId), 0);
    }

    function test_withdrawCreditRefusesNothingAndZeroAddress() public {
        vm.expectRevert(INoxMachineBondTypes.NothingToWithdraw.selector);
        bond.withdrawCredit(address(1));
        vm.expectRevert(Guarded.ZeroAddress.selector);
        bond.withdrawCredit(address(0));
    }
}
