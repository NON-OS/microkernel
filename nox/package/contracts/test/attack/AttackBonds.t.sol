// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice THREAT-MODEL X3: bond borrowed for a block (a flash loan) or
/// added just in time buys no jury seat, and bond that has entered cannot
/// leave for 21 days, so no loan can be repaid out of it.
contract AttackBondsTest is WorkFixture {
    uint256 internal constant WHALE = 100_000 ether;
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

    function _drawWith(bytes32 seed) private returns (INoxJury.Panel memory) {
        uint64 at = jury.panelOf(juryId).drawBlock;
        vm.roll(uint256(at) + 1);
        vm.setBlockhash(at, seed);
        jury.draw(juryId);
        return jury.panelOf(juryId);
    }

    /// The whale holds 95% of all bond and is never drawn, for any seed.
    function testFuzz_attack_aFlashBondIsNeverDrawn(bytes32 seed) public {
        vm.assume(seed != bytes32(0));
        Rig memory whale = registered(WHALE);
        INoxJury.Panel memory p = _drawWith(seed);
        for (uint256 i; i < 5; ++i) {
            assertTrue(p.jurors[i] != whale.machineId);
        }
    }

    function test_attack_aFlashBondCannotLeaveForTwentyOneDays() public {
        uint256 t0 = vm.getBlockTimestamp();
        Rig memory whale = registered(WHALE);
        vm.startPrank(whale.owner);
        bond.requestExit(whale.machineId);
        vm.expectRevert(
            abi.encodeWithSelector(INoxMachineBondTypes.ExitPending.selector, t0 + 21 days)
        );
        bond.withdrawBond(whale.machineId);
        vm.warp(t0 + 21 days);
        bond.withdrawBond(whale.machineId);
        vm.stopPrank();
        assertEq(bond.credit(whale.owner), WHALE);
    }

    function test_attack_aTopUpJustBeforeTheDrawAddsNoOdds() public {
        uint256 weight = bond.drawWeight();
        mint(address(this), WHALE);
        nox.approve(address(bond), WHALE);
        bond.topUpBond(city[0].machineId, WHALE);
        assertEq(bond.drawWeight(), weight);
        assertEq(bond.warming(city[0].machineId), WHALE);
    }
}
