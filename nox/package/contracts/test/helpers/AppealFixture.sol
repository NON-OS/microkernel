// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IWorkTypes} from "../../src/interfaces/IWorkTypes.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {WorkFixture} from "./WorkFixture.sol";

/// @notice A contested escrowed order, a seller, twelve other machines (two
/// panels' worth) and an appellant holding one appeal deposit.
abstract contract AppealFixture is WorkFixture {
    uint256 internal constant ABSENT = type(uint256).max;
    Rig internal seller;
    address internal buyer = makeAddr("buyer");
    address internal appellant = makeAddr("appellant");
    bytes32 internal orderId;
    bytes32 internal juryId;
    uint256 internal deposit;

    function setUp() public override {
        super.setUp();
        seller = registered(MIN_BOND);
        grow(12);
        funded(buyer, 10_000 ether);
        bytes32 escrowed = listed(seller, listing(1, 3, 200 ether, makeAddr("payout"), bytes32(0)));
        vm.startPrank(buyer);
        orderId = work.buyEscrowed(escrowed, 200 ether);
        work.contest(orderId);
        vm.stopPrank();
        juryId = Ids.jury(address(jury), 2, orderId, 0);
        deposit = jury.APPEAL_SEATS() * bond.seatLock();
        mint(appellant, deposit);
        vm.prank(appellant);
        nox.approve(address(jury), deposit);
    }

    function _appeal() internal returns (bytes32 appealId) {
        vm.prank(appellant);
        appealId = jury.appeal(juryId);
    }

    function _state() internal view returns (IWorkTypes.OrderState) {
        return work.orderOf(orderId).state;
    }

    function _solvent() internal view {
        assertEq(nox.balanceOf(address(jury)), jury.held() + jury.totalCredit());
    }
}
