// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Guarded} from "../../src/common/Guarded.sol";
import {IWorkEvents} from "../../src/interfaces/IWorkEvents.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

contract WorkPoolsTest is WorkFixture {
    Rig internal seller;
    address internal payout = makeAddr("payout");
    address internal other = makeAddr("other creator");
    address internal buyer = makeAddr("buyer");

    function setUp() public override {
        super.setUp();
        seller = registered(MIN_BOND);
        funded(buyer, 10_000 ether);
        bytes32 one = listed(seller, listing(1, 1, 300 ether, payout, bytes32(0)));
        bytes32 two = listed(seller, listing(2, 1, 100 ether, other, bytes32(0)));
        vm.startPrank(buyer);
        work.buy(one, 300 ether);
        work.buy(two, 100 ether);
        vm.stopPrank();
    }

    function test_creatorsShareTheirPoolByFeesPaidOnceTheEpochEnds() public {
        vm.prank(payout);
        vm.expectRevert(abi.encodeWithSelector(IWorkEvents.EpochNotOver.selector, 0));
        work.claimPool(2, 0, payout);
        vm.warp(block.timestamp + 7 days);
        vm.prank(payout);
        work.claimPool(2, 0, payout);
        vm.prank(other);
        work.claimPool(2, 0, other);
        assertEq(nox.balanceOf(payout), 3 ether);
        assertEq(nox.balanceOf(other), 1 ether);
        vm.prank(payout);
        vm.expectRevert(IWorkEvents.NothingToClaim.selector);
        work.claimPool(2, 0, payout);
        assertTrue(balanceSheet());
    }

    function test_washBuyingRecoversAtMostAFifthOfTheFee() public {
        address farm = funded(makeAddr("farm"), 10_000 ether);
        bytes32 own = listed(seller, listing(3, 1, 1_000 ether, farm, "farm"));
        uint256 before = nox.balanceOf(farm);
        vm.prank(farm);
        work.buy(own, 1_000 ether);
        vm.warp(block.timestamp + 7 days);
        vm.startPrank(farm);
        work.withdrawCredit(farm);
        work.claimPool(2, 0, farm);
        vm.stopPrank();
        uint256 fee = 50 ether;
        assertLe(before - nox.balanceOf(farm), fee);
        assertGe(before - nox.balanceOf(farm), fee * 8 / 10);
    }

    function test_pauseStopsInflowsButNeverExits() public {
        vm.prank(guardian);
        work.pause();
        bytes32 id = Ids.listing(address(work), seller.machineId, keccak256("x"), 0);
        vm.prank(buyer);
        vm.expectRevert(Guarded.IsPaused.selector);
        work.buy(id, 1);
        vm.prank(buyer);
        vm.expectRevert(Guarded.IsPaused.selector);
        work.open(payout, id, 1 ether, uint64(block.timestamp + 30 days), buyer);
        vm.prank(payout);
        work.withdrawCredit(payout);
        assertEq(nox.balanceOf(payout), 285 ether);
        vm.warp(block.timestamp + 7 days);
        vm.prank(other);
        work.claimPool(2, 0, other);
    }

    function test_theGuardianCannotChangeParametersOrTakeFunds() public {
        uint256 before = nox.balanceOf(address(work));
        vm.startPrank(guardian);
        vm.expectRevert(Guarded.NotTimelock.selector);
        work.setCap(type(uint256).max);
        vm.expectRevert(Guarded.NotTimelock.selector);
        work.setJuryFee(0);
        vm.expectRevert(Guarded.NotTimelock.selector);
        work.unpause();
        vm.expectRevert(IWorkEvents.NothingToWithdraw.selector);
        work.withdrawCredit(guardian);
        vm.stopPrank();
        assertEq(nox.balanceOf(address(work)), before);
    }

    function test_heldFundsNeverPassTheCap() public {
        vm.prank(timelock);
        work.setCap(50 ether);
        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(IWorkEvents.OverCap.selector, 100 ether, 50 ether));
        work.open(payout, "s", 100 ether, uint64(block.timestamp + 30 days), buyer);
    }
}
