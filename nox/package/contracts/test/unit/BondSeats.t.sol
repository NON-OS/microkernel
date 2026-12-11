// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {DrawTree} from "../../src/lib/DrawTree.sol";
import {DrawBondHarness} from "../helpers/DrawHarness.sol";
import {MockNox} from "../helpers/MockNox.sol";

/// @notice Jury seats on the bond (review J1): a seat is taken only against
/// the bond of the epoch start, and an exit waits for every seat owed.
contract BondSeatsTest is Test {
    uint256 internal constant MIN_BOND = 1_000 ether;
    MockNox internal nox;
    DrawBondHarness internal bond;
    address internal jury = makeAddr("jury");
    address internal owner = makeAddr("owner");
    bytes32 internal id = keccak256("seated machine");

    function setUp() public {
        vm.roll(1_000);
        vm.warp(1_800_000_000);
        nox = new MockNox();
        bond = new DrawBondHarness(nox, makeAddr("settlement"), jury, MIN_BOND);
        nox.mint(address(this), MIN_BOND);
        nox.approve(address(bond), MIN_BOND);
        bond.enrol(id, owner, keccak256("release"), MIN_BOND);
    }

    function _nextEpoch() private {
        vm.roll((block.number / DrawTree.EPOCH_BLOCKS + 1) * DrawTree.EPOCH_BLOCKS + 10);
    }

    function test_aMachineEnrolledInThisEpochIsNotDrawable() public {
        vm.prank(jury);
        vm.expectRevert(abi.encodeWithSelector(INoxMachineBondTypes.NotDrawable.selector, id));
        bond.seat(id, 100 ether);
        _nextEpoch();
        vm.prank(jury);
        bond.seat(id, 100 ether);
        assertEq(bond.machineOf(id).locked, 100 ether);
    }

    function test_anExitWaitsForEverySeatOwed() public {
        bond.setOwing(id, 1, 0);
        vm.prank(owner);
        bond.requestExit(id);
        vm.warp(block.timestamp + bond.EXIT_DELAY());
        vm.prank(owner);
        vm.expectRevert(abi.encodeWithSelector(INoxMachineBondTypes.StillOwed.selector, id));
        bond.withdrawBond(id);
    }

    function test_owingPast96BitsIsRefused() public {
        vm.expectRevert(INoxMachineBondTypes.AmountOutOfRange.selector);
        bond.setOwing(id, 2 ** 96, 0);
    }
}
