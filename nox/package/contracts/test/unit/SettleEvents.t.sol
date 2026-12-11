// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IWorkEvents} from "../../src/interfaces/IWorkEvents.sol";
import {IWorkTypes} from "../../src/interfaces/IWorkTypes.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {Vouchers} from "../../src/lib/Vouchers.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice The settlement's logs for a listing, its orders and a channel,
/// field by field, topics and data. The OS decodes Purchased and
/// ChannelOpened (userland/settle_proto, nonos_nox_receipt), so a field out of place
/// here is a wrong receipt there.
contract SettleEventsTest is WorkFixture {
    Rig internal seller;
    address internal buyer = makeAddr("buyer");
    address internal payout = makeAddr("payout");
    address internal host = makeAddr("host");
    address internal meter;
    uint256 internal meterKey;

    function setUp() public override {
        super.setUp();
        seller = registered(MIN_BOND);
        funded(buyer, 1_000 ether);
        (meter, meterKey) = makeAddrAndKey("meter");
        funded(meter, 1_000 ether);
    }

    function _expiry() private view returns (uint64) {
        // The fixture's clock is a fixed date well inside uint64.
        // forge-lint: disable-next-line(unsafe-typecast)
        return uint64(vm.getBlockTimestamp() + 30 days);
    }

    function test_aPaidSaleLogsListingPurchaseFeeAndClose() public {
        IWorkTypes.Listing memory l = listing(1, 1, 100 ether, payout, bytes32(0));
        bytes32 id = Ids.listing(address(work), seller.machineId, l.contentHash, l.salt);
        vm.expectEmit(address(work));
        emit IWorkEvents.Listed(id, seller.machineId, 1, 1, 100 ether, payout);
        listed(seller, l);
        bytes32 orderId = Ids.order(address(work), buyer, id, 0);
        vm.expectEmit(address(work));
        emit IWorkEvents.Purchased(orderId, id, buyer, 100 ether, false);
        vm.expectEmit(address(work));
        emit IWorkEvents.FeeTaken(orderId, 5 ether, work.epochNow());
        vm.expectEmit(address(work));
        emit IWorkEvents.OrderClosed(orderId, 1);
        vm.prank(buyer);
        work.buy(id, 100 ether);
        vm.expectEmit(address(work));
        emit IWorkEvents.CreditWithdrawn(payout, buyer, 95 ether);
        vm.prank(payout);
        work.withdrawCredit(buyer);
        vm.expectEmit(address(work));
        emit IWorkEvents.Delisted(id);
        vm.prank(seller.operator);
        work.delist(id);
    }

    function test_anEscrowedSaleLogsEscrowAndCloseOnConfirm() public {
        bytes32 id = listed(seller, listing(1, 3, 100 ether, payout, bytes32(0)));
        bytes32 orderId = Ids.order(address(work), buyer, id, 0);
        vm.expectEmit(address(work));
        emit IWorkEvents.Purchased(orderId, id, buyer, 100 ether, true);
        vm.prank(buyer);
        work.buyEscrowed(id, 100 ether);
        vm.expectEmit(address(work));
        emit IWorkEvents.OrderClosed(orderId, 1);
        vm.prank(buyer);
        work.confirm(orderId);
    }

    function test_aChannelLogsOpenTopUpSettleAndClose() public {
        uint64 expiry = _expiry();
        bytes32 channelId = Ids.channel(address(work), meter, host, bytes32(0), 0);
        vm.expectEmit(address(work));
        emit IWorkEvents.ChannelOpened(
            channelId, meter, host, bytes32(0), 100 ether, expiry, 0, meter
        );
        vm.prank(meter);
        work.open(host, bytes32(0), 100 ether, expiry, meter);
        vm.expectEmit(address(work));
        emit IWorkEvents.ChannelToppedUp(channelId, 150 ether);
        vm.prank(meter);
        work.topUp(channelId, 50 ether);
        Vouchers.Voucher[] memory vs = new Vouchers.Voucher[](1);
        vs[0] = Vouchers.Voucher(
            channelId, meter, host, bytes32(0), keccak256("unit"), 40 ether, 1, expiry, bytes32(0)
        );
        bytes[] memory sigs = new bytes[](1);
        Vouchers.Voucher memory v = vs[0];
        bytes32 hash = keccak256(
            abi.encode(
                Vouchers.TYPEHASH,
                v.channelId,
                v.payer,
                v.payee,
                v.listingId,
                v.unit,
                v.cumulative,
                v.seq,
                v.expiry,
                v.usageRoot
            )
        );
        sigs[0] = signDigest(meterKey, typedDigest(address(work), hash));
        vm.expectEmit(address(work));
        emit IWorkEvents.ChannelSettled(channelId, 40 ether, 40 ether);
        work.settle(vs, sigs);
        vm.warp(expiry + work.GRACE());
        vm.expectEmit(address(work));
        emit IWorkEvents.ChannelClosed(channelId, 110 ether);
        work.close(channelId);
        assertTrue(balanceSheet());
    }
}
