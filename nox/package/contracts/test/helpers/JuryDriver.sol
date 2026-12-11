// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {Ids} from "../../src/lib/Ids.sol";
import {AppealWait} from "./AppealWait.sol";

/// @notice Drives a panel the way its jurors' operators would: draw, commit,
/// reveal, resolve, and let the appeal window pass. The fixture names the
/// jury and each juror's operator.
abstract contract JuryDriver is AppealWait {
    function drivenJury() internal view virtual returns (INoxJury);

    function operatorFor(bytes32 machineId) internal view virtual returns (address);

    /// @dev decide(), then lets the appeal window pass unappealed.
    function judge(bytes32 juryId, uint256[5] memory votes) internal {
        decide(juryId, votes);
        settleAppeal(drivenJury(), juryId);
    }

    /// @dev Draws the panel, has juror i commit and reveal votes[i] (a vote
    /// of type(uint256).max abstains), and resolves.
    function decide(bytes32 juryId, uint256[5] memory votes) internal {
        vm.roll(block.number + 6);
        drivenJury().draw(juryId);
        voteOn(juryId, votes);
    }

    /// @dev decide() for a panel already drawn.
    function voteOn(bytes32 juryId, uint256[5] memory votes) internal {
        INoxJury j = drivenJury();
        INoxJury.Panel memory p = j.panelOf(juryId);
        for (uint256 i; i < 5; ++i) {
            if (votes[i] == type(uint256).max) continue;
            bytes32 m = p.jurors[i];
            vm.prank(operatorFor(m));
            j.commitVote(juryId, m, Ids.voteCommit(juryId, m, votes[i], bytes32(i)));
        }
        vm.warp(p.commitEnd);
        for (uint256 i; i < 5; ++i) {
            if (votes[i] == type(uint256).max) continue;
            vm.prank(operatorFor(p.jurors[i]));
            j.revealVote(juryId, p.jurors[i], votes[i], bytes32(i));
        }
        vm.warp(p.revealEnd);
        j.resolve(juryId);
    }

    function all(uint256 v) internal pure returns (uint256[5] memory votes) {
        for (uint256 i; i < 5; ++i) {
            votes[i] = v;
        }
    }
}
