// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {NoxFlow} from "../../src/lib/NoxFlow.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice Calls NoxFlow directly, so its own refusals can be tested.
contract FlowCaller {
    function pull(IERC20 nox, address from, uint256 amount) external {
        NoxFlow.pull(nox, from, amount);
    }

    function send(IERC20 nox, address to, uint256 amount) external {
        NoxFlow.send(nox, to, amount);
    }
}

/// @notice THREAT-MODEL X12: NOX V3_1 refuses a transfer of zero between
/// non-exempt addresses (`test_theTokenRefusesZeroAndAFreeSaleSendsNone`,
/// fork), so nothing here moves zero. Every pull and send goes through
/// NoxFlow, which refuses zero with ZeroAmount before the token is called;
/// the settlement's bounty also checks its reward first. A free sale, which
/// may hold nothing, skips the pull instead.
contract ZeroAmountsTest is WorkFixture {
    address internal payer = makeAddr("payer");

    function setUp() public override {
        super.setUp();
        funded(payer, 1_000 ether);
    }

    function _expiry() private view returns (uint64) {
        // The fixture's clock is a fixed date well inside uint64.
        // forge-lint: disable-next-line(unsafe-typecast)
        return uint64(vm.getBlockTimestamp() + 30 days);
    }

    function test_aChannelOfZeroIsRefused() public {
        uint64 expiry = _expiry();
        vm.prank(payer);
        vm.expectRevert(NoxFlow.ZeroAmount.selector);
        work.open(makeAddr("host"), bytes32(0), 0, expiry, payer);
    }

    function test_aTopUpOfZeroIsRefused() public {
        uint64 expiry = _expiry();
        vm.startPrank(payer);
        bytes32 channelId = work.open(makeAddr("host"), bytes32(0), 10 ether, expiry, payer);
        vm.expectRevert(NoxFlow.ZeroAmount.selector);
        work.topUp(channelId, 0);
        vm.stopPrank();
        assertEq(work.held(), 10 ether);
        assertTrue(balanceSheet());
    }

    function test_aBountyOfZeroIsRefused() public {
        uint64 claimEnd = _expiry();
        vm.prank(payer);
        vm.expectRevert(NoxFlow.ZeroAmount.selector);
        work.post(keccak256("vault"), 0, claimEnd, claimEnd + 1 days);
    }

    function test_aBondTopUpOfZeroIsRefused() public {
        Rig memory g = registered(MIN_BOND);
        uint256 before = bond.machineOf(g.machineId).bond;
        vm.prank(g.operator);
        vm.expectRevert(NoxFlow.ZeroAmount.selector);
        bond.topUpBond(g.machineId, 0);
        assertEq(bond.machineOf(g.machineId).bond, before);
    }

    function test_theFlowItselfMovesNoZero() public {
        FlowCaller flow = new FlowCaller();
        mint(address(flow), 1 ether);
        vm.expectRevert(NoxFlow.ZeroAmount.selector);
        flow.pull(nox, payer, 0);
        vm.expectRevert(NoxFlow.ZeroAmount.selector);
        flow.send(nox, payer, 0);
        flow.send(nox, payer, 1 ether);
        assertEq(nox.balanceOf(address(flow)), 0);
    }
}
