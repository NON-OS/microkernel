// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {NoxFlow} from "../../src/lib/NoxFlow.sol";
import {ForkFixture} from "./ForkFixture.sol";

/// @notice What the live NOX V3_1 token does to the work contracts, and that
/// they keep its rules: whole pulls only, never a zero transfer, payouts a
/// blacklist cannot hold hostage.
contract ForkTokenTest is ForkFixture {
    Rig internal seller;
    address internal payout = makeAddr("payout");
    address internal buyer = makeAddr("buyer");
    bytes32 internal listingId;

    function setUp() public override {
        super.setUp();
        seller = registered(MIN_BOND);
        funded(buyer, 10_000 ether);
        listingId = listed(seller, listing(1, 1, 100 ether, payout, bytes32(0)));
    }

    function test_itIsTheLiveV3_1Token() public view {
        assertEq(NOX.noxVersion(), "NONOS_NOX_MAINNET_V3_1");
        assertEq(block.number, BLOCK);
    }

    function test_aTransferFeeIsRefusedUntilTheContractIsExempt() public {
        chargeTransfers(300);
        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(NoxFlow.FeeCharged.selector, 100 ether, 97 ether));
        work.buy(listingId, 100 ether);
        exempt();
        vm.prank(buyer);
        work.buy(listingId, 100 ether);
        vm.prank(payout);
        work.withdrawCredit(payout);
        assertEq(NOX.balanceOf(payout), 95 ether);
        assertTrue(balanceSheet());
    }

    function test_theTokenRefusesZeroAndAFreeSaleSendsNone() public {
        vm.prank(buyer);
        vm.expectRevert(bytes("8"));
        assertFalse(NOX.transfer(payout, 0));
        bytes32 free = listed(seller, listing(2, 1, 0, payout, bytes32(0)));
        vm.prank(buyer);
        work.buy(free, 0);
        assertEq(work.credit(payout), 0);
    }

    function test_aBlacklistedPayoutBlocksOnlyItself() public {
        vm.prank(buyer);
        work.buy(listingId, 100 ether);
        vm.prank(SAFE);
        NOX.setBlacklist(payout, true);
        vm.prank(payout);
        vm.expectRevert();
        work.withdrawCredit(payout);
        assertEq(work.credit(payout), 95 ether);
        vm.prank(treasury);
        work.withdrawCredit(treasury);
        assertEq(NOX.balanceOf(treasury), 0.5 ether);
    }

    /// V3_1 checks only a transfer's own sender and recipient, so credit owed
    /// to a blacklisted account still reaches an address it names.
    function test_creditOfABlacklistedAccountLeavesToAnotherAddress() public {
        vm.prank(buyer);
        work.buy(listingId, 100 ether);
        vm.prank(SAFE);
        NOX.setBlacklist(payout, true);
        address cold = makeAddr("cold wallet");
        vm.prank(payout);
        work.withdrawCredit(cold);
        assertEq(NOX.balanceOf(cold), 95 ether);
    }

    /// THREAT-MODEL T10: the token's Safe can freeze the contract itself.
    function test_theSafeCanFreezeTheSettlementAndNothingHereStopsIt() public {
        vm.prank(buyer);
        work.buy(listingId, 100 ether);
        vm.prank(SAFE);
        NOX.setBlacklist(address(work), true);
        vm.prank(payout);
        vm.expectRevert();
        work.withdrawCredit(payout);
    }
}
