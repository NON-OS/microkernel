// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice THREAT-MODEL X4 and X13: the draw's seed is a block hash fixed
/// before anyone can see it, a caller cannot wait for a seed it likes, and
/// nobody can open a panel too large to draw.
contract AttackDrawTest is WorkFixture {
    Rig internal seller;
    address internal buyer = makeAddr("buyer");
    bytes32 internal juryId;

    function setUp() public override {
        super.setUp();
        seller = registered(MIN_BOND);
        grow(7);
        funded(buyer, 1_000 ether);
        bytes32 escrowed = listed(seller, listing(1, 3, 200 ether, makeAddr("payout"), bytes32(0)));
        vm.startPrank(buyer);
        bytes32 orderId = work.buyEscrowed(escrowed, 200 ether);
        work.contest(orderId);
        vm.stopPrank();
        juryId = Ids.jury(address(jury), 2, orderId, 0);
    }

    function test_attack_nobodyDrawsBeforeTheSeedBlockExists() public {
        uint64 at = jury.panelOf(juryId).drawBlock;
        vm.roll(at);
        vm.expectRevert(INoxJury.TooEarly.selector);
        jury.draw(juryId);
    }

    /// Past 256 blocks the seed is gone; the draw moves to a block not yet
    /// made instead of taking whatever hash a late caller prefers.
    function test_attack_waitingOutTheSeedMovesTheDrawForward() public {
        uint64 at = jury.panelOf(juryId).drawBlock;
        vm.roll(uint256(at) + 300);
        jury.draw(juryId);
        INoxJury.Panel memory p = jury.panelOf(juryId);
        assertEq(uint8(p.state), uint8(INoxJury.PanelState.Open));
        assertEq(p.seated, 0);
        assertEq(p.drawBlock, block.number + 5);
    }

    function test_attack_anOverlongExclusionIsRefused() public {
        vm.prank(address(work));
        vm.expectRevert(INoxJury.WrongState.selector);
        jury.open(2, keccak256("x"), new bytes32[](10));
    }

    function test_attack_onlyTheSettlementOrAClientOpensAPanel() public {
        vm.expectRevert(INoxJury.NotSettlement.selector);
        jury.open(2, keccak256("x"), new bytes32[](0));
    }
}
