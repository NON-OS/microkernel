// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Vm} from "forge-std/Vm.sol";
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {INoxProofBounty as P} from "../../src/interfaces/INoxProofBounty.sol";
import {SealedFixture} from "../helpers/SealedFixture.sol";

/// @notice PROOF-BOUNTY.md P21, P22 and P25: what a sealed bounty pays, and
/// to whom when the seal is missing or does not open.
contract ProofSealedPayTest is SealedFixture {
    function test_aSealedBountyPaysTheEarliestPassingClaim() public {
        INoxJury.Panel memory panel = jury.panelOf(juryId);
        bytes32[5] memory keys;
        for (uint256 i; i < 5; ++i) {
            keys[i] = proofs.sealKey(panel.jurors[i]);
        }
        // The log the OS reads (nonos_nox_work sealed.rs), field by field.
        vm.expectEmit(address(proofs));
        emit P.Sealed(bountyId, juryId, panel.jurors, keys, wraps());
        sealPanel(juryId);
        voteOn(juryId, all(6));
        settleAppeal(jury, juryId);
        assertEq(proofs.credit(city[1].owner), REWARD);
        assertTrue(proofSheet());
    }

    function test_anUnsealedPanelPaysTheRevealedClaimants() public {
        voteOn(juryId, all(6));
        vm.recordLogs();
        settleAppeal(jury, juryId);
        Vm.Log[] memory logs = vm.getRecordedLogs();
        uint256 defaulted;
        for (uint256 i; i < logs.length; ++i) {
            if (logs[i].emitter != address(proofs) || logs[i].topics[0] != P.Defaulted.selector) {
                continue;
            }
            assertEq(logs[i].topics[1], bountyId);
            assertEq(logs[i].data, abi.encode(uint8(2)), "two revealed claims paid");
            ++defaulted;
        }
        assertEq(defaulted, 1);
        assertEq(proofs.credit(city[1].owner), REWARD / 2);
        assertEq(proofs.credit(city[2].owner), REWARD / 2);
        assertEq(proofs.credit(city[0].owner), 0, "an unrevealed claim is paid nothing");
        assertEq(proofs.credit(poster), 0);
        assertEq(proofs.held(), REWARD + JURY_FEE, "only the public bounty is still held");
        assertTrue(proofSheet());
    }

    function test_aSealTheJuryCannotOpenPaysTheRevealedClaimants() public {
        sealPanel(juryId);
        voteOn(juryId, all(1 << 7));
        settleAppeal(jury, juryId);
        assertEq(proofs.credit(city[1].owner), REWARD / 2);
        assertEq(proofs.credit(poster), 0);
        assertTrue(proofSheet());
    }

    function test_anAppealPanelIsSealedLikeTheFirst() public {
        sealPanel(juryId);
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
        sealPanel(appealId);
        voteOn(appealId, all(4));
        assertEq(proofs.credit(city[2].owner), REWARD, "the appeal's verdict is final");
        assertTrue(proofSheet());
    }
}
