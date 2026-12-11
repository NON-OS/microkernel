// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxProofBounty as P} from "../../src/interfaces/INoxProofBounty.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {ProofFixture} from "../helpers/ProofFixture.sol";

/// @notice PROOF-BOUNTY.md P23 and P24: a sealed-tests bounty keeps vote
/// bit 7 for the seal, and a poster who never sealed gains nothing from a
/// jury that fails.
contract ProofSealedLimitsTest is ProofFixture {
    uint256 internal constant ABSENT = type(uint256).max;

    function setUp() public override {
        super.setUp();
        bytes32 next = Ids.proofBounty(address(proofs), poster, proofs.postNonce(poster));
        vm.prank(poster);
        bountyId = proofs.postSealed(
            Ids.vault(next, keccak256("tests"), keccak256("key")), REWARD, t0 + 3 days, t0 + 5 days
        );
    }

    function test_aSealedBountyTakesAtMostSevenClaims() public {
        for (uint256 i; i < 7; ++i) {
            commitBy(i);
        }
        bytes32 c = Ids.proofCommit(bountyId, city[7].machineId, proofOf(7), bytes32(uint256(7)));
        vm.prank(city[7].operator);
        vm.expectRevert(P.TooManyClaims.selector);
        proofs.commit(bountyId, city[7].machineId, c);
    }

    function test_aFailedJuryOnAnUnsealedBountyPaysTheClaimantsNotThePoster() public {
        commitBy(0);
        vm.warp(t0 + 3 days);
        revealBy(0);
        vm.warp(t0 + 5 days);
        bytes32 juryId = proofs.judge(bountyId);
        uint256[5] memory none = [ABSENT, ABSENT, ABSENT, ABSENT, ABSENT];
        decide(juryId, none);
        decide(juryId, none);
        assertEq(proofs.credit(city[0].owner), REWARD);
        assertEq(proofs.credit(poster), 0);
        assertEq(proofs.credit(treasury), JURY_FEE);
        assertEq(uint8(proofs.bountyOf(bountyId).state), uint8(P.State.Closed));
        assertTrue(proofSheet());
    }
}
