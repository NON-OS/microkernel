// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IWorkEvents} from "../../src/interfaces/IWorkEvents.sol";
import {IWorkTypes} from "../../src/interfaces/IWorkTypes.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {Statements} from "../../src/lib/Statements.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice The settlement's refusals that no other test names: a listing
/// that exists, is malformed or under-staked; a channel, listing or pool
/// that does not exist; a listing bought the wrong way; and an order
/// confirmed or contested by someone other than its buyer.
contract SettleRefusalsTest is WorkFixture {
    Rig internal seller;
    address internal buyer = makeAddr("buyer");
    address internal payout = makeAddr("payout");

    function setUp() public override {
        super.setUp();
        seller = registered(MIN_BOND);
        funded(buyer, 1_000 ether);
    }

    /// @dev Signs `l` as `seller`, then lists it expecting `err`; the
    /// signing reads the bond, so it must come before the expectation.
    function _refused(IWorkTypes.Listing memory l, bytes memory err) private {
        bytes32 id = Ids.listing(address(work), seller.machineId, l.contentHash, l.salt);
        Statements.Statement memory s =
            statement(seller, Statements.LISTING, id, 0, keccak256(abi.encode(l)));
        bytes memory sig = sign(seller, s);
        vm.expectRevert(err);
        work.list(l, s, sig);
    }

    function test_aListingIsListedOnce() public {
        IWorkTypes.Listing memory l = listing(1, 1, 10 ether, payout, bytes32(0));
        bytes32 id = listed(seller, l);
        _refused(l, abi.encodeWithSelector(IWorkEvents.ListingExists.selector, id));
    }

    function test_aMalformedListingIsRefused() public {
        bytes memory bad = abi.encodeWithSelector(IWorkEvents.BadListing.selector);
        _refused(listing(0, 1, 10 ether, payout, bytes32(0)), bad);
        _refused(listing(5, 1, 10 ether, payout, bytes32(0)), bad);
        _refused(listing(1, 4, 10 ether, payout, bytes32(0)), bad);
    }

    function test_aListingStakedUnderOneSeatIsRefused() public {
        IWorkTypes.Listing memory l = listing(1, 1, 10 ether, payout, bytes32(0));
        uint256 seat = bond.seatLock();
        l.stake = seat - 1;
        _refused(l, abi.encodeWithSelector(IWorkEvents.StakeTooSmall.selector, seat - 1, seat));
    }

    function test_unknownListingsChannelsAndPoolsAreNamed() public {
        bytes32 nothing = keccak256("nothing");
        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(IWorkEvents.UnknownListing.selector, nothing));
        work.buy(nothing, 10 ether);
        vm.expectRevert(abi.encodeWithSelector(IWorkEvents.UnknownChannel.selector, nothing));
        work.close(nothing);
        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(IWorkEvents.UnknownChannel.selector, nothing));
        work.topUp(nothing, 1 ether);
        vm.expectRevert(abi.encodeWithSelector(IWorkEvents.UnknownPool.selector, uint8(5)));
        work.claimPool(5, 0, buyer);
    }

    function test_aListingIsBoughtOnlyByItsPriceModel() public {
        bytes32 perUse = listed(seller, listing(1, 2, 10 ether, payout, bytes32(0)));
        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(IWorkEvents.WrongPriceModel.selector, uint8(2)));
        work.buy(perUse, 10 ether);
        bytes32 paid = listed(seller, listing(1, 1, 10 ether, payout, bytes32(0)));
        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(IWorkEvents.WrongPriceModel.selector, uint8(1)));
        work.buyEscrowed(paid, 10 ether);
    }

    function test_aChannelMustOutliveTheGrace() public {
        // The fixture's clock is a fixed date well inside uint64.
        // forge-lint: disable-next-line(unsafe-typecast)
        uint64 expiry = uint64(vm.getBlockTimestamp()) + work.GRACE();
        vm.prank(buyer);
        vm.expectRevert(abi.encodeWithSelector(IWorkEvents.BadExpiry.selector, expiry));
        work.open(payout, bytes32(0), 1 ether, expiry, buyer);
    }

    function test_onlyTheBuyerConfirmsOrContests() public {
        bytes32 id = listed(seller, listing(1, 3, 10 ether, payout, bytes32(0)));
        vm.prank(buyer);
        bytes32 orderId = work.buyEscrowed(id, 10 ether);
        vm.expectRevert(IWorkEvents.NotBuyer.selector);
        work.confirm(orderId);
        vm.expectRevert(IWorkEvents.NotBuyer.selector);
        work.contest(orderId);
        vm.prank(buyer);
        work.confirm(orderId);
        assertTrue(balanceSheet());
    }
}
