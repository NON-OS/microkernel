// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {WorkFixture} from "../helpers/WorkFixture.sol";

/// @notice THREAT-MODEL X5, what is left to a caller once the seed block
/// exists: nothing. Whoever draws, at whatever block the seed's hash is
/// still readable and whatever the clock says, seats the same five; and an
/// attacker who sees the seed and then adds bond, to a machine it has or a
/// new one, changes no seat, because new bond warms for WARMUP before it
/// weighs in the draw.
contract AttackDrawGrindTest is WorkFixture {
    bytes32 internal juryId;
    uint64 internal seedBlock;

    function setUp() public override {
        super.setUp();
        Rig memory seller = registered(MIN_BOND);
        grow(9);
        address buyer = funded(makeAddr("buyer"), 1_000 ether);
        bytes32 escrowed = listed(seller, listing(1, 3, 200 ether, makeAddr("payout"), bytes32(0)));
        vm.startPrank(buyer);
        bytes32 orderId = work.buyEscrowed(escrowed, 200 ether);
        work.contest(orderId);
        vm.stopPrank();
        juryId = Ids.jury(address(jury), 2, orderId, 0);
        seedBlock = jury.panelOf(juryId).drawBlock;
    }

    /// @dev The five seated by a draw at the first block that can make it.
    function _honest() private returns (bytes32 seats) {
        uint256 snap = vm.snapshotState();
        vm.roll(uint256(seedBlock) + 1);
        jury.draw(juryId);
        seats = keccak256(abi.encode(jury.panelOf(juryId).jurors));
        vm.revertToState(snap);
    }

    function testFuzz_attack_noCallerOrMomentChangesTheSeats(
        address caller,
        uint256 late,
        uint256 clock
    ) public {
        bytes32 honest = _honest();
        vm.roll(uint256(seedBlock) + bound(late, 1, 256));
        vm.warp(vm.getBlockTimestamp() + bound(clock, 0, 365 days));
        vm.prank(caller);
        jury.draw(juryId);
        INoxJury.Panel memory p = jury.panelOf(juryId);
        assertEq(uint8(p.state), uint8(INoxJury.PanelState.Drawn));
        assertEq(keccak256(abi.encode(p.jurors)), honest, "the same five");
    }

    function test_attack_bondAddedAfterTheSeedChangesNoSeat() public {
        bytes32 honest = _honest();
        vm.roll(uint256(seedBlock) + 1);
        address whale = funded(makeAddr("whale"), 200 * MIN_BOND);
        vm.startPrank(whale);
        nox.approve(address(bond), type(uint256).max);
        bond.topUpBond(city[0].machineId, 100 * MIN_BOND);
        vm.stopPrank();
        registered(50 * MIN_BOND);
        jury.draw(juryId);
        assertEq(keccak256(abi.encode(jury.panelOf(juryId).jurors)), honest, "the same five");
    }
}
