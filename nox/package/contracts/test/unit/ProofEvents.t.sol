// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Vm} from "forge-std/Vm.sol";
import {INoxProofBounty as P} from "../../src/interfaces/INoxProofBounty.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {ProofFixture} from "../helpers/ProofFixture.sol";

/// @notice The proof bounty's logs: a bounty posted, a claim committed and
/// revealed, judging opened, a win and each way a bounty goes unmet,
/// credit withdrawn, a seal key and a new fee, field by field. Sealed and
/// Defaulted are checked in ProofSealedPay.t.sol.
contract ProofEventsTest is ProofFixture {
    uint256 internal constant ABSENT = type(uint256).max;

    /// @dev Whether the bounty left exactly one `sig` log for `bountyId`
    /// carrying `data`.
    function _logged(Vm.Log[] memory logs, bytes32 sig, bytes memory data)
        private
        view
        returns (bool)
    {
        uint256 n;
        for (uint256 i; i < logs.length; ++i) {
            Vm.Log memory l = logs[i];
            if (l.emitter != address(proofs) || l.topics[0] != sig) continue;
            if (l.topics[1] == bountyId && keccak256(l.data) == keccak256(data)) ++n;
        }
        return n == 1;
    }

    function _revealed() private returns (bytes32 juryId) {
        commitBy(0);
        vm.warp(t0 + 3 days);
        revealBy(0);
        vm.warp(t0 + 5 days);
        juryId = proofs.judge(bountyId);
    }

    function test_aPostCommitRevealAndJudgingAreLogged() public {
        bytes32 next = Ids.proofBounty(address(proofs), poster, proofs.postNonce(poster));
        vm.expectEmit(address(proofs));
        emit P.Posted(next, poster, STATEMENT, REWARD, t0 + 3 days, t0 + 5 days);
        vm.prank(poster);
        proofs.post(STATEMENT, REWARD, t0 + 3 days, t0 + 5 days);
        bytes32 m = city[0].machineId;
        bytes32 c = Ids.proofCommit(bountyId, m, proofOf(0), bytes32(0));
        vm.expectEmit(address(proofs));
        emit P.Committed(bountyId, m, 0, c);
        commitBy(0);
        vm.warp(t0 + 3 days);
        vm.expectEmit(address(proofs));
        emit P.Revealed(bountyId, m, 0, proofOf(0));
        revealBy(0);
        vm.warp(t0 + 5 days);
        bytes32 juryId = Ids.jury(address(jury), proofs.SUBJECT_PROOF(), bountyId, 0);
        vm.expectEmit(address(proofs));
        emit P.Judging(bountyId, juryId);
        proofs.judge(bountyId);
    }

    function test_aWinIsLoggedAndItsCreditWithdrawn() public {
        bytes32 juryId = _revealed();
        decide(juryId, all(1));
        vm.recordLogs();
        settleAppeal(jury, juryId);
        Vm.Log[] memory logs = vm.getRecordedLogs();
        assertTrue(_logged(logs, P.Won.selector, abi.encode(proofOf(0))), "Won");
        bool credited;
        for (uint256 i; i < logs.length; ++i) {
            if (logs[i].emitter != address(proofs) || logs[i].topics[0] != P.Credited.selector) {
                continue;
            }
            if (logs[i].topics[1] != bytes32(uint256(uint160(city[0].owner)))) continue;
            assertEq(logs[i].data, abi.encode(REWARD));
            credited = true;
        }
        assertTrue(credited, "the winner's owner is credited the reward");
        vm.expectEmit(address(proofs));
        emit P.CreditWithdrawn(city[0].owner, poster, REWARD);
        vm.prank(city[0].owner);
        proofs.withdrawCredit(poster);
    }

    function test_eachWayABountyGoesUnmetIsLogged() public {
        vm.warp(t0 + 5 days);
        vm.expectEmit(address(proofs));
        emit P.Unmet(bountyId, 1);
        proofs.judge(bountyId);
        vm.warp(t0);
        vm.prank(poster);
        bountyId = proofs.post(STATEMENT, REWARD, t0 + 3 days, t0 + 5 days);
        bytes32 juryId = _revealed();
        decide(juryId, all(0));
        vm.recordLogs();
        settleAppeal(jury, juryId);
        assertTrue(
            _logged(vm.getRecordedLogs(), P.Unmet.selector, abi.encode(uint8(2))), "none passed"
        );
        vm.warp(t0);
        vm.prank(poster);
        bountyId = proofs.post(STATEMENT, REWARD, t0 + 3 days, t0 + 5 days);
        juryId = _revealed();
        decide(juryId, [uint256(1), ABSENT, ABSENT, ABSENT, ABSENT]);
        vm.recordLogs();
        decide(juryId, [uint256(1), ABSENT, ABSENT, ABSENT, ABSENT]);
        assertTrue(
            _logged(vm.getRecordedLogs(), P.Unmet.selector, abi.encode(uint8(3))), "jury failed"
        );
    }

    function test_aSealKeyAndANewFeeAreLogged() public {
        vm.expectEmit(address(proofs));
        emit P.SealKeySet(city[0].machineId, keccak256("x25519 public key"));
        vm.prank(city[0].operator);
        proofs.setSealKey(city[0].machineId, keccak256("x25519 public key"));
        vm.expectEmit(address(proofs));
        emit P.JuryFeeSet(7 ether);
        vm.prank(timelock);
        proofs.setJuryFee(7 ether);
    }
}
