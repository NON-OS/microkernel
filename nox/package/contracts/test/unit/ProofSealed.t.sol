// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {INoxProofBounty as P} from "../../src/interfaces/INoxProofBounty.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {ProofFixture} from "../helpers/ProofFixture.sol";

/// @notice PROOF-BOUNTY.md P18 to P24: hidden tests sealed to the drawn
/// jurors, and the poster's default when the seal is missing or does not
/// open.
contract ProofSealedTest is ProofFixture {
    bytes32 internal publicId;
    bytes32 internal juryId;

    function setUp() public override {
        super.setUp();
        publicId = bountyId;
        bytes32 next = Ids.proofBounty(address(proofs), poster, proofs.postNonce(poster));
        vm.prank(poster);
        bountyId = proofs.postSealed(
            Ids.vault(next, keccak256("tests"), keccak256("key")), REWARD, t0 + 3 days, t0 + 5 days
        );
        assertEq(bountyId, next);
        for (uint256 i = 3; i < city.length; ++i) {
            vm.prank(city[i].operator);
            proofs.setSealKey(city[i].machineId, keccak256(abi.encode("x25519", i)));
        }
        commitBy(0);
        commitBy(1);
        commitBy(2);
        vm.warp(t0 + 3 days);
        revealBy(1);
        revealBy(2);
        vm.warp(t0 + 5 days);
        juryId = proofs.judge(bountyId);
        vm.roll(block.number + 6);
        jury.draw(juryId);
    }

    function _wraps() internal pure returns (bytes[5] memory w) {
        for (uint256 i; i < 5; ++i) {
            w[i] = new bytes(80);
        }
    }

    function _seal(bytes32 panelId) internal {
        vm.prank(poster);
        proofs.seal(bountyId, panelId, _wraps());
    }

    function test_aWrapIsTheEightyBytesUserlandMakes() public view {
        assertEq(proofs.WRAP_LEN(), 80);
    }

    function test_onlyItsOperatorSetsASealKey() public {
        vm.expectRevert(P.NotOperator.selector);
        proofs.setSealKey(city[0].machineId, bytes32(uint256(1)));
    }

    function test_aSealGoesOnceToTheDrawnPanelFromThePoster() public {
        vm.expectRevert(P.NotPoster.selector);
        proofs.seal(bountyId, juryId, _wraps());
        bytes[5] memory short = _wraps();
        short[3] = new bytes(79);
        vm.prank(poster);
        vm.expectRevert(abi.encodeWithSelector(P.BadWrap.selector, 3));
        proofs.seal(bountyId, juryId, short);
        vm.prank(poster);
        bytes32 other = keccak256("another panel");
        vm.expectRevert(abi.encodeWithSelector(P.NotItsPanel.selector, other));
        proofs.seal(bountyId, other, _wraps());
        _seal(juryId);
        assertEq(proofs.sealOf(juryId), keccak256(abi.encode(_wraps())));
        vm.prank(poster);
        vm.expectRevert(abi.encodeWithSelector(P.AlreadySealed.selector, juryId));
        proofs.seal(bountyId, juryId, _wraps());
    }

    function test_noSealAfterThePanelsCommitWindow() public {
        vm.warp(jury.panelOf(juryId).commitEnd);
        vm.prank(poster);
        vm.expectRevert(P.TooLate.selector);
        proofs.seal(bountyId, juryId, _wraps());
    }

    function test_aPublicBountyIsNeverSealed() public {
        vm.prank(poster);
        vm.expectRevert(P.NotSealedTests.selector);
        proofs.seal(publicId, juryId, _wraps());
    }

    function test_aSealedBountyPaysTheEarliestPassingClaim() public {
        _seal(juryId);
        voteOn(juryId, all(6));
        settleAppeal(jury, juryId);
        assertEq(proofs.credit(city[1].owner), REWARD);
        assertTrue(proofSheet());
    }

    function test_anUnsealedPanelPaysTheRevealedClaimants() public {
        voteOn(juryId, all(6));
        settleAppeal(jury, juryId);
        assertEq(proofs.credit(city[1].owner), REWARD / 2);
        assertEq(proofs.credit(city[2].owner), REWARD / 2);
        assertEq(proofs.credit(city[0].owner), 0, "an unrevealed claim is paid nothing");
        assertEq(proofs.credit(poster), 0);
        assertEq(proofs.held(), REWARD + JURY_FEE, "only the public bounty is still held");
        assertTrue(proofSheet());
    }

    function test_aSealTheJuryCannotOpenPaysTheRevealedClaimants() public {
        _seal(juryId);
        voteOn(juryId, all(1 << 7));
        settleAppeal(jury, juryId);
        assertEq(proofs.credit(city[1].owner), REWARD / 2);
        assertEq(proofs.credit(poster), 0);
        assertTrue(proofSheet());
    }

    function test_anAppealPanelIsSealedLikeTheFirst() public {
        _seal(juryId);
        voteOn(juryId, all(6));
        address appellant = makeAddr("appellant");
        uint256 deposit = jury.APPEAL_SEATS() * bond.seatLock();
        mint(appellant, deposit);
        vm.startPrank(appellant);
        nox.approve(address(jury), deposit);
        bytes32 appealId = jury.appeal(juryId);
        vm.stopPrank();
        vm.roll(block.number + 6);
        jury.draw(appealId);
        assertEq(uint8(jury.panelOf(appealId).state), uint8(INoxJury.PanelState.Drawn));
        _seal(appealId);
        voteOn(appealId, all(4));
        assertEq(proofs.credit(city[2].owner), REWARD, "the appeal's verdict is final");
        assertTrue(proofSheet());
    }
}
