// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {INoxReleaseRegistry as R} from "../../src/interfaces/INoxReleaseRegistry.sol";
import {ForkFixture} from "./ForkFixture.sol";

/// @notice The release registry on the live NOX V3_1 token: a challenge
/// pulls its fee and stake whole, a jury refutes a digest three machines
/// attested, and the challenger withdraws the stake and the provers' half
/// of each slashed bond as NOX.
contract ForkRegistryTest is ForkFixture {
    bytes32 internal constant BAD = keccak256("a backdoored build");
    address internal challenger = makeAddr("challenger");

    function setUp() public override {
        super.setUp();
        exempt();
        grow(9);
        mint(challenger, 1_000 ether);
        vm.prank(challenger);
        NOX.approve(address(registry), type(uint256).max);
    }

    function test_aRefutedDigestPaysTheChallengerOnTheLiveToken() public {
        vm.prank(makeAddr("publisher"));
        bytes32 anchor =
            registry.publish(keccak256("source"), keccak256("recipe"), keccak256("good"));
        for (uint256 i; i < 3; ++i) {
            vm.prank(city[i].operator);
            registry.attest(anchor, city[i].machineId, BAD);
        }
        uint256 before = NOX.balanceOf(challenger);
        vm.prank(challenger);
        bytes32 juryId = registry.challenge(anchor, BAD);
        assertEq(before - NOX.balanceOf(challenger), JURY_FEE + ANCHOR_STAKE, "pulled whole");
        judge(juryId, all(0));
        for (uint256 i; i < 3; ++i) {
            INoxMachineBondTypes.Machine memory m = bond.machineOf(city[i].machineId);
            assertEq(uint8(m.status), uint8(INoxMachineBondTypes.Status.Slashed));
        }
        assertEq(
            uint8(registry.claimOf(keccak256(abi.encode(anchor, BAD))).state),
            uint8(R.ClaimState.Refuted)
        );
        uint256 had = NOX.balanceOf(challenger);
        vm.startPrank(challenger);
        registry.withdrawCredit(challenger);
        bond.withdrawCredit(challenger);
        vm.stopPrank();
        assertEq(NOX.balanceOf(challenger) - had, ANCHOR_STAKE + 3 * (MIN_BOND / 2));
        assertEq(NOX.balanceOf(address(registry)), registry.totalCredit() + registry.held());
    }
}
