// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IWorkEvents} from "../../src/interfaces/IWorkEvents.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {Vouchers} from "../../src/lib/Vouchers.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

contract WorkChannelsTest is WorkFixture {
    address internal meter;
    uint256 internal meterKey;
    address internal host = makeAddr("host");
    address internal reclaim = makeAddr("reclaim");
    bytes32 internal constant UNIT = keccak256("NONOS.nox.unit.second.v1");
    bytes32 internal constant LISTING_ID = "session listing";
    bytes32 internal channelId;
    uint64 internal expiry;

    function setUp() public override {
        super.setUp();
        (meter, meterKey) = makeAddrAndKey("meter");
        funded(meter, 1_000 ether);
        expiry = uint64(block.timestamp + 30 days);
        vm.prank(meter);
        channelId = work.open(host, LISTING_ID, 100 ether, expiry, reclaim);
    }

    function _voucher(uint256 cumulative, uint64 seq)
        private
        view
        returns (Vouchers.Voucher[] memory vs, bytes[] memory sigs)
    {
        vs = new Vouchers.Voucher[](1);
        sigs = new bytes[](1);
        vs[0] = Vouchers.Voucher(
            channelId, meter, host, LISTING_ID, UNIT, cumulative, seq, expiry, bytes32(0)
        );
        bytes32 hash = keccak256(
            abi.encode(
                Vouchers.TYPEHASH,
                channelId,
                meter,
                host,
                LISTING_ID,
                UNIT,
                cumulative,
                seq,
                expiry,
                bytes32(0)
            )
        );
        sigs[0] = signDigest(meterKey, typedDigest(address(work), hash));
    }

    function test_theVoucherTypehashIsTheMeters() public pure {
        assertEq(
            Vouchers.TYPEHASH, 0x6481006cfbd6bb98804dafc05500eb2c23dbdb5206a1d046cdb9b2621c2780fe
        );
    }

    function test_theChannelIdIsTheMetersDerivation() public view {
        assertEq(channelId, Ids.channel(address(work), meter, host, LISTING_ID, 0));
        assertEq(work.openNonce(meter), 1);
        assertEq(work.deposited(channelId), 100 ether);
    }

    function test_settlePaysTheDifferenceAndSkipsStaleVouchers() public {
        (Vouchers.Voucher[] memory v1, bytes[] memory s1) = _voucher(10 ether, 1);
        work.settle(v1, s1);
        assertEq(work.credit(host), 9.5 ether);
        (Vouchers.Voucher[] memory v2, bytes[] memory s2) = _voucher(25 ether, 2);
        work.settle(v2, s2);
        work.settle(v1, s1);
        assertEq(work.settled(channelId), 25 ether);
        assertEq(work.credit(host), 23.75 ether);
        assertTrue(balanceSheet());
    }

    function test_refusesAVoucherAboveTheDepositOrNotByThePayer() public {
        (Vouchers.Voucher[] memory v, bytes[] memory s) = _voucher(101 ether, 1);
        vm.expectRevert(abi.encodeWithSelector(IWorkEvents.BadVoucher.selector, 0));
        work.settle(v, s);
        (v, s) = _voucher(1 ether, 1);
        v[0].cumulative = 2 ether;
        vm.expectRevert(abi.encodeWithSelector(IWorkEvents.BadVoucher.selector, 0));
        work.settle(v, s);
    }

    function test_closeReturnsTheRestAfterExpiryAndGrace() public {
        (Vouchers.Voucher[] memory v, bytes[] memory s) = _voucher(40 ether, 1);
        vm.warp(expiry + 1 days - 1);
        work.settle(v, s);
        vm.expectRevert(IWorkEvents.TooEarly.selector);
        work.close(channelId);
        vm.warp(expiry + 1 days);
        work.close(channelId);
        assertEq(work.credit(reclaim), 60 ether);
        assertTrue(work.closed(channelId));
        vm.expectRevert(abi.encodeWithSelector(IWorkEvents.BadVoucher.selector, 0));
        work.settle(v, s);
        assertTrue(balanceSheet());
    }

    function test_aListedChannelMustPayTheListingsPayout() public {
        Rig memory g = registered(MIN_BOND);
        bytes32 id = listed(g, listing(4, 2, 1 ether, host, bytes32(0)));
        vm.startPrank(meter);
        vm.expectRevert(IWorkEvents.PayeeMismatch.selector);
        work.open(makeAddr("someone else"), id, 1 ether, expiry, reclaim);
        work.open(host, id, 1 ether, expiry, reclaim);
        vm.stopPrank();
    }

    function test_topUpAddsToTheDepositUntilExpiry() public {
        vm.prank(meter);
        work.topUp(channelId, 50 ether);
        assertEq(work.deposited(channelId), 150 ether);
        assertTrue(balanceSheet());
        vm.warp(expiry);
        vm.prank(meter);
        vm.expectRevert(IWorkEvents.WrongState.selector);
        work.topUp(channelId, 1 ether);
    }
}
