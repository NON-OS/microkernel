// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Ids} from "../../src/lib/Ids.sol";
import {ForkFixture} from "./ForkFixture.sol";

/// @notice A sealed-tests proof bounty on the live NOX V3_1 token: posted
/// and paid whole once the proof bounty is fee exempt like the rest.
contract ForkSealedTest is ForkFixture {
    uint256 internal constant REWARD = 400 ether;
    address internal poster = makeAddr("poster");

    function setUp() public override {
        super.setUp();
        exempt();
        grow(9);
        mint(poster, 1_000 ether);
        vm.prank(poster);
        NOX.approve(address(proofs), type(uint256).max);
    }

    function _wraps() private pure returns (bytes[5] memory w) {
        for (uint256 i; i < 5; ++i) {
            w[i] = new bytes(80);
        }
    }

    function test_aSealedBountyIsPaidWholeOnTheLiveToken() public {
        uint64 t0 = uint64(vm.getBlockTimestamp());
        bytes32 id = Ids.proofBounty(address(proofs), poster, 0);
        uint256 before = NOX.balanceOf(poster);
        vm.prank(poster);
        proofs.postSealed(
            Ids.vault(id, keccak256("tests"), keccak256("key")), REWARD, t0 + 1 days, t0 + 2 days
        );
        assertEq(before - NOX.balanceOf(poster), REWARD + JURY_FEE, "pulled whole");
        bytes32 proof = keccak256("proof");
        vm.prank(city[0].operator);
        proofs.commit(id, city[0].machineId, Ids.proofCommit(id, city[0].machineId, proof, "salt"));
        vm.warp(t0 + 1 days);
        vm.prank(city[0].operator);
        proofs.reveal(id, city[0].machineId, proof, "salt");
        vm.warp(t0 + 2 days);
        bytes32 juryId = proofs.judge(id);
        for (uint256 i = 1; i < city.length; ++i) {
            vm.prank(city[i].operator);
            proofs.setSealKey(city[i].machineId, keccak256(abi.encode(i)));
        }
        vm.roll(block.number + 6);
        jury.draw(juryId);
        vm.prank(poster);
        proofs.seal(id, juryId, _wraps());
        voteOn(juryId, all(1));
        settleAppeal(jury, juryId);
        address winner = city[0].owner;
        uint256 had = NOX.balanceOf(winner);
        vm.prank(winner);
        proofs.withdrawCredit(winner);
        assertEq(NOX.balanceOf(winner) - had, REWARD, "the winner withdraws the reward whole");
        assertEq(NOX.balanceOf(address(proofs)), proofs.totalCredit() + proofs.held());
    }
}
