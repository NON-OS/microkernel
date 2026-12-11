// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {JuryDraw} from "./JuryDraw.sol";
import {Ids} from "../lib/Ids.sol";

/// @notice Commit-reveal votes, sent by each juror's operator: a commit in
/// the first window, its reveal in the second, so no juror sees another's
/// vote before committing.
abstract contract JuryVotes is JuryDraw {
    function commitVote(bytes32 juryId, bytes32 machineId, bytes32 commit) external {
        Panel storage p = _drawnBy(juryId, machineId);
        if (block.timestamp >= p.commitEnd) revert TooLate();
        uint256 i = _seatOf(p, machineId);
        if (p.commits[i] != bytes32(0) || commit == bytes32(0)) revert AlreadyVoted();
        p.commits[i] = commit;
        emit VoteCommitted(juryId, machineId);
    }

    function revealVote(bytes32 juryId, bytes32 machineId, uint256 vote, bytes32 salt) external {
        Panel storage p = _drawnBy(juryId, machineId);
        if (block.timestamp < p.commitEnd) revert TooEarly();
        if (block.timestamp >= p.revealEnd) revert TooLate();
        uint256 i = _seatOf(p, machineId); // i < 5
        if (p.revealed & (1 << i) != 0) revert AlreadyVoted();
        if (Ids.voteCommit(juryId, machineId, vote, salt) != p.commits[i]) revert BadReveal();
        p.votes[i] = vote;
        // forge-lint: disable-next-line(unsafe-typecast)
        p.revealed |= uint8(1 << i);
        emit VoteRevealed(juryId, machineId, vote);
    }

    function _drawnBy(bytes32 juryId, bytes32 machineId) private view returns (Panel storage p) {
        p = _panel(juryId);
        if (p.state != PanelState.Drawn) revert WrongState();
        if (msg.sender != bond.operatorOf(machineId)) revert NotOperator();
    }
}
