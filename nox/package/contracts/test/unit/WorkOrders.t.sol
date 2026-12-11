// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IWorkEvents} from "../../src/interfaces/IWorkEvents.sol";
import {IWorkTypes} from "../../src/interfaces/IWorkTypes.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {Statements} from "../../src/lib/Statements.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

contract WorkOrdersTest is WorkFixture {
    Rig internal seller;
    address internal payout = makeAddr("payout");
    address internal buyer = makeAddr("buyer");

    function setUp() public override {
        super.setUp();
        seller = registered(MIN_BOND);
        funded(buyer, 10_000 ether);
    }

    function test_aPaidInstallPaysTheCreatorLessTheFee() public {
        bytes32 id = listed(seller, listing(1, 1, 100 ether, payout, bytes32(0)));
        assertEq(bond.machineOf(seller.machineId).locked, MIN_BOND / 10);
        vm.prank(buyer);
        bytes32 orderId = work.buy(id, 100 ether);
        assertEq(work.credit(payout), 95 ether);
        assertEq(work.credit(treasury), 0.5 ether);
        assertEq(work.poolPot(0, 2), 1 ether);
        assertEq(work.poolPot(0, 1), 3.5 ether);
        assertEq(work.weightOf(0, 2, payout), 5 ether);
        assertEq(uint8(work.orderOf(orderId).state), uint8(IWorkTypes.OrderState.Paid));
        assertTrue(balanceSheet());
    }

    function test_refusesAPriceAboveTheBuyersLimit() public {
        bytes32 id = listed(seller, listing(1, 1, 100 ether, payout, bytes32(0)));
        vm.prank(buyer);
        vm.expectRevert(
            abi.encodeWithSelector(IWorkEvents.PriceAbove.selector, 100 ether, 99 ether)
        );
        work.buy(id, 99 ether);
    }

    function test_aListingMustBeSignedByItsMachine() public {
        IWorkTypes.Listing memory l = listing(1, 1, 1 ether, payout, bytes32(0));
        Rig memory other = registered(MIN_BOND);
        bytes32 id = Ids.listing(address(work), seller.machineId, l.contentHash, l.salt);
        Statements.Statement memory s =
            statement(seller, Statements.LISTING, id, 0, keccak256(abi.encode(l)));
        bytes memory forged = sign(other, s);
        vm.expectRevert(IWorkEvents.BadStatement.selector);
        work.list(l, s, forged);
    }

    function test_escrowPaysOnConfirmOrAfterTheWindow() public {
        bytes32 id = listed(seller, listing(2, 3, 40 ether, payout, bytes32(0)));
        vm.startPrank(buyer);
        bytes32 a = work.buyEscrowed(id, 40 ether);
        bytes32 b = work.buyEscrowed(id, 40 ether);
        work.confirm(a);
        vm.stopPrank();
        assertEq(work.credit(payout), 38 ether);
        vm.expectRevert(IWorkEvents.TooEarly.selector);
        work.collect(b);
        vm.warp(block.timestamp + 3 days);
        work.collect(b);
        assertEq(work.credit(payout), 76 ether);
        assertEq(work.held(), 0);
        assertTrue(balanceSheet());
    }

    function test_delistingKeepsTheStakeUntilOpenOrdersClose() public {
        bytes32 id = listed(seller, listing(2, 3, 40 ether, payout, bytes32(0)));
        vm.prank(buyer);
        bytes32 o = work.buyEscrowed(id, 40 ether);
        vm.prank(seller.operator);
        work.delist(id);
        assertEq(bond.machineOf(seller.machineId).locked, MIN_BOND / 10);
        vm.prank(buyer);
        work.confirm(o);
        assertEq(bond.machineOf(seller.machineId).locked, 0);
        vm.prank(buyer);
        vm.expectPartialRevert(IWorkEvents.MachineInactive.selector);
        work.buy(id, 40 ether);
    }

    function test_aSlashedSellerSellsNothing() public {
        bytes32 id = listed(seller, listing(1, 1, 1 ether, payout, bytes32(0)));
        vm.prank(address(jury));
        bond.slashFor(seller.machineId, buyer);
        vm.prank(buyer);
        vm.expectPartialRevert(IWorkEvents.MachineInactive.selector);
        work.buy(id, 1 ether);
    }

    function test_theFeeNeverExceedsTenPercent() public {
        vm.prank(timelock);
        vm.expectRevert(abi.encodeWithSelector(IWorkEvents.FeeTooHigh.selector, 1001));
        work.setFeeBps(1001);
        vm.prank(guardian);
        vm.expectRevert();
        work.setFeeBps(100);
    }
}
