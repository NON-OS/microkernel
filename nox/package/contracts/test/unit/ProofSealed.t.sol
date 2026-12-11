// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxProofBounty as P} from "../../src/interfaces/INoxProofBounty.sol";
import {SealedFixture} from "../helpers/SealedFixture.sol";

/// @notice PROOF-BOUNTY.md P18 to P20: who seals what, and when.
contract ProofSealedTest is SealedFixture {
    function test_aWrapIsTheEightyBytesUserlandMakes() public view {
        assertEq(proofs.WRAP_LEN(), 80);
    }

    function test_onlyItsOperatorSetsASealKey() public {
        vm.expectRevert(P.NotOperator.selector);
        proofs.setSealKey(city[0].machineId, bytes32(uint256(1)));
    }

    function test_aSealGoesOnceToTheDrawnPanelFromThePoster() public {
        vm.expectRevert(P.NotPoster.selector);
        proofs.seal(bountyId, juryId, wraps());
        bytes[5] memory short = wraps();
        short[3] = new bytes(79);
        vm.prank(poster);
        vm.expectRevert(abi.encodeWithSelector(P.BadWrap.selector, 3));
        proofs.seal(bountyId, juryId, short);
        vm.prank(poster);
        bytes32 other = keccak256("another panel");
        vm.expectRevert(abi.encodeWithSelector(P.NotItsPanel.selector, other));
        proofs.seal(bountyId, other, wraps());
        sealPanel(juryId);
        assertEq(proofs.sealOf(juryId), keccak256(abi.encode(wraps())));
        vm.prank(poster);
        vm.expectRevert(abi.encodeWithSelector(P.AlreadySealed.selector, juryId));
        proofs.seal(bountyId, juryId, wraps());
    }

    function test_noSealAfterThePanelsCommitWindow() public {
        vm.warp(jury.panelOf(juryId).commitEnd);
        vm.prank(poster);
        vm.expectRevert(P.TooLate.selector);
        proofs.seal(bountyId, juryId, wraps());
    }

    function test_aPublicBountyIsNeverSealed() public {
        vm.prank(poster);
        vm.expectRevert(P.NotSealedTests.selector);
        proofs.seal(publicId, juryId, wraps());
    }
}
