// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Ids} from "../../src/lib/Ids.sol";
import {Statements} from "../../src/lib/Statements.sol";
import {Vouchers} from "../../src/lib/Vouchers.sol";
import {ForkFixture} from "./ForkFixture.sol";

/// @notice Every price model and the bond's life, end to end on the live
/// NOX V3_1 token with fee-exempt contracts: TPM registration through the
/// mainnet P-256 precompile, purchase, pay-per-use, escrow judged by a
/// jury, a bounty, a slash, an exit, and every payout withdrawn as NOX.
contract ForkFlowsTest is ForkFixture {
    address internal buyer = makeAddr("buyer");
    address internal creator = makeAddr("creator");
    Rig internal seller;

    function setUp() public override {
        super.setUp();
        exempt();
        grow(12);
        seller = city[0];
        funded(buyer, 50_000 ether);
    }

    function _withdraw(address who) private returns (uint256) {
        uint256 before = NOX.balanceOf(who);
        vm.prank(who);
        work.withdrawCredit(who);
        return NOX.balanceOf(who) - before;
    }

    function test_aPaidInstall() public {
        bytes32 id = listed(seller, listing(1, 1, 250 ether, creator, bytes32(0)));
        vm.prank(buyer);
        work.buy(id, 250 ether);
        assertEq(_withdraw(creator), 237.5 ether);
        assertTrue(balanceSheet());
    }

    function test_payPerUseThroughTheMetersVoucher() public {
        (address meter, uint256 key) = makeAddrAndKey("meter");
        funded(meter, 1_000 ether);
        bytes32 id = listed(seller, listing(4, 2, 1 ether, creator, bytes32(0)));
        uint64 expiry = uint64(block.timestamp + 30 days);
        vm.prank(meter);
        bytes32 channelId = work.open(creator, id, 500 ether, expiry, meter);
        Vouchers.Voucher[] memory vs = new Vouchers.Voucher[](1);
        vs[0] = Vouchers.Voucher(
            channelId,
            meter,
            creator,
            id,
            keccak256("NONOS.nox.unit.install.v1"),
            120 ether,
            7,
            expiry,
            0
        );
        bytes[] memory sigs = new bytes[](1);
        sigs[0] = signDigest(
            key, typedDigest(address(work), keccak256(abi.encode(Vouchers.TYPEHASH, vs[0])))
        );
        work.settle(vs, sigs);
        vm.warp(expiry + 1 days);
        work.close(channelId);
        assertEq(_withdraw(creator), 114 ether);
        assertEq(_withdraw(meter), 380 ether);
        assertTrue(balanceSheet());
    }

    function test_anEscrowedSaleTheJuryRejectsSlashesTheSeller() public {
        bytes32 id = listed(seller, listing(2, 3, 900 ether, creator, bytes32(0)));
        vm.startPrank(buyer);
        bytes32 orderId = work.buyEscrowed(id, 900 ether);
        work.contest(orderId);
        vm.stopPrank();
        judge(Ids.jury(address(jury), 2, orderId, 0), all(0));
        assertEq(_withdraw(buyer), 900 ether);
        uint256 before = NOX.balanceOf(buyer);
        vm.prank(buyer);
        bond.withdrawCredit(buyer);
        assertEq(NOX.balanceOf(buyer) - before, MIN_BOND / 2);
        assertTrue(balanceSheet());
    }

    /// The appeal deposit moves on the live token whole, once the jury is
    /// exempt like the other contracts; a reversal refunds it.
    function test_anAppealReversesAVerdictOnTheLiveToken() public {
        bytes32 id = listed(seller, listing(2, 3, 900 ether, creator, bytes32(0)));
        vm.startPrank(buyer);
        bytes32 orderId = work.buyEscrowed(id, 900 ether);
        work.contest(orderId);
        vm.stopPrank();
        bytes32 juryId = Ids.jury(address(jury), 2, orderId, 0);
        decide(juryId, all(1));
        address appellant = funded(makeAddr("appellant"), 1_000 ether);
        uint256 deposit = jury.APPEAL_SEATS() * bond.seatLock();
        vm.startPrank(appellant);
        NOX.approve(address(jury), deposit);
        bytes32 appealId = jury.appeal(juryId);
        vm.stopPrank();
        assertEq(NOX.balanceOf(address(jury)), deposit);
        decide(appealId, all(0));
        assertEq(_withdraw(buyer), 900 ether);
        uint256 before = NOX.balanceOf(appellant);
        vm.prank(appellant);
        jury.withdrawCredit(appellant);
        assertEq(NOX.balanceOf(appellant) - before, deposit);
        assertEq(NOX.balanceOf(address(jury)), 0);
        assertTrue(balanceSheet());
    }

    function test_aBountyWonUnderAHiddenVault() public {
        address poster = funded(makeAddr("poster"), 5_000 ether);
        bytes32 bountyId = Ids.bounty(address(work), poster, 0);
        vm.prank(poster);
        work.post(
            Ids.vault(bountyId, "vault", "key"),
            2_000 ether,
            uint64(block.timestamp + 3 days),
            uint64(block.timestamp + 5 days)
        );
        Statements.Statement memory s = statement(seller, Statements.CLAIM, bountyId, 0, "patch");
        bytes memory sig = sign(seller, s);
        work.claimBounty(bountyId, s, sig);
        vm.warp(block.timestamp + 3 days);
        vm.prank(poster);
        work.openVault(bountyId, "vault", "key");
        judge(Ids.jury(address(jury), 1, bountyId, 0), all(1));
        assertEq(_withdraw(seller.owner), 1_900 ether);
        assertTrue(balanceSheet());
    }

    function test_aBondLeavesTwentyOneDaysAfterExit() public {
        vm.prank(seller.owner);
        bond.requestExit(seller.machineId);
        vm.warp(block.timestamp + 21 days);
        vm.startPrank(seller.owner);
        bond.withdrawBond(seller.machineId);
        bond.withdrawCredit(seller.owner);
        vm.stopPrank();
        assertEq(NOX.balanceOf(seller.owner), MIN_BOND);
    }
}
