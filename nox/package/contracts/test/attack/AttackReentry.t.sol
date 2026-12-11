// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";
import {ReentrantNox, Reenterer} from "../helpers/ReentrantNox.sol";

/// @notice THREAT-MODEL X11: even under a token that calls the recipient
/// back mid-transfer, a second withdrawal inside the first pays nothing.
contract AttackReentryTest is WorkFixture {
    Rig internal seller;
    address internal buyer = makeAddr("buyer");
    Reenterer internal thief;

    function token() internal override returns (IERC20) {
        return new ReentrantNox();
    }

    function setUp() public override {
        super.setUp();
        seller = registered(MIN_BOND);
        funded(buyer, 1_000 ether);
        thief = new Reenterer();
    }

    function test_attack_aPayeeReenteringTheSettlementIsPaidOnce() public {
        bytes32 id = listed(seller, listing(1, 1, 100 ether, address(thief), bytes32(0)));
        vm.prank(buyer);
        work.buy(id, 100 ether);
        uint256 owed = work.credit(address(thief));
        thief.aim(address(work), abi.encodeCall(work.withdrawCredit, (address(thief))));
        ReentrantNox(address(nox)).hook(address(thief));
        vm.prank(address(thief));
        work.withdrawCredit(address(thief));
        assertTrue(thief.tried());
        assertFalse(thief.succeeded());
        assertEq(nox.balanceOf(address(thief)), owed);
        assertTrue(balanceSheet());
    }

    function test_attack_aPayeeReenteringTheBondIsPaidOnce() public {
        Rig memory liar = registered(MIN_BOND);
        vm.prank(address(work));
        bond.slashFor(liar.machineId, address(thief));
        uint256 owed = bond.credit(address(thief));
        thief.aim(address(bond), abi.encodeCall(bond.withdrawCredit, (address(thief))));
        ReentrantNox(address(nox)).hook(address(thief));
        vm.prank(address(thief));
        bond.withdrawCredit(address(thief));
        assertTrue(thief.tried());
        assertFalse(thief.succeeded());
        assertEq(nox.balanceOf(address(thief)), owed);
    }
}
