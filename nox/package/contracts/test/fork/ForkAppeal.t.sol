// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20Errors} from "@openzeppelin/contracts/interfaces/draft-IERC6093.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {ForkFixture} from "./ForkFixture.sol";

/// @notice An appeal on the live NOX V3_1 token: twelve machines, enough
/// for a first panel and an appeal panel that excludes it.
contract ForkAppealTest is ForkFixture {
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
        // The jury has no zero-address check of its own: the live token
        // (its current implementation, THREAT-MODEL X15) refuses the
        // transfer, and the credit stays.
        vm.prank(appellant);
        vm.expectRevert(
            abi.encodeWithSelector(IERC20Errors.ERC20InvalidReceiver.selector, address(0))
        );
        jury.withdrawCredit(address(0));
        assertEq(jury.credit(appellant), deposit);
        uint256 before = NOX.balanceOf(appellant);
        vm.prank(appellant);
        jury.withdrawCredit(appellant);
        assertEq(NOX.balanceOf(appellant) - before, deposit);
        assertEq(NOX.balanceOf(address(jury)), 0);
        assertTrue(balanceSheet());
    }
}
