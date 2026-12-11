// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {EvenSplit} from "../lib/EvenSplit.sol";
import {ProofState} from "./ProofState.sol";

/// @notice Judging a proof bounty after its reveal window. A jury of five
/// bonded machines, none of them a claimant, runs the deterministic check
/// on every revealed proof: `lake build` against the sealed statement and
/// check_axioms. Bit i of the verdict is claim i's proof passing. The
/// earliest revealed claim whose bit is set wins the reward; the jurors who
/// voted with the outcome share the fee. No passing proof, or a jury that
/// fails, returns the reward to the poster.
abstract contract ProofJudging is ProofState {
    function judge(bytes32 bountyId) external nonReentrant returns (bytes32 juryId) {
        Bounty storage b = bounties[bountyId];
        if (b.state != State.Open) revert WrongState(b.state);
        if (block.timestamp < b.revealEnd) revert TooEarly();
        if (b.revealed == 0) {
            _close(b, b.poster, b.reward + b.juryFee);
            emit Unmet(bountyId, UNMET_NO_PROOF);
            return bytes32(0);
        }
        bytes32[] memory exclude = new bytes32[](b.claims);
        for (uint256 i; i < b.claims; ++i) {
            exclude[i] = b.claimants[i];
        }
        juryId = jury.open(SUBJECT_PROOF, bountyId, exclude);
        (b.state, b.juryId) = (State.Judging, juryId);
        bountyOfJury[juryId] = bountyId;
        emit Judging(bountyId, juryId);
    }

    function onVerdict(bytes32 juryId, uint256 outcome, bool failed, address[] calldata winners)
        external
        nonReentrant
    {
        if (msg.sender != address(jury)) revert NotJury();
        bytes32 bountyId = bountyOfJury[juryId];
        if (bountyId == bytes32(0)) revert UnknownJury(juryId);
        delete bountyOfJury[juryId];
        Bounty storage b = bounties[bountyId];
        bool unsealed = b.sealedTests && sealOf[juryId] == bytes32(0);
        if (failed && unsealed) {
            held -= b.juryFee;
            _credit(treasury, b.juryFee);
            return _default(bountyId, b);
        }
        if (failed) {
            _close(b, b.poster, b.reward + b.juryFee);
            emit Unmet(bountyId, UNMET_JURY_FAILED);
            return;
        }
        _payJurors(b.juryFee, winners);
        if (unsealed || (b.sealedTests && (outcome >> SEAL_FAILED_BIT) & 1 != 0)) {
            return _default(bountyId, b);
        }
        for (uint256 i; i < b.claims; ++i) {
            if (b.revealed & (1 << i) != 0 && (outcome >> i) & 1 != 0) {
                bytes32 winner = b.claimants[i];
                _close(b, bond.ownerOf(winner), b.reward);
                emit Won(bountyId, winner, b.proofs[i]);
                return;
            }
        }
        _close(b, b.poster, b.reward);
        emit Unmet(bountyId, UNMET_NONE_PASSED);
    }

    /// @dev The poster did not seal the tests, or the jury found the seal
    /// did not open them: the reward goes to the revealed claimants in equal
    /// shares, the remainder to the treasury.
    function _default(bytes32 bountyId, Bounty storage b) private {
        uint8 n = 0;
        for (uint256 i; i < b.claims; ++i) {
            if (b.revealed & (1 << i) != 0) ++n;
        }
        (uint256 share, uint256 rest) = EvenSplit.split(b.reward, n);
        for (uint256 i; i < b.claims; ++i) {
            if (b.revealed & (1 << i) != 0) _credit(bond.ownerOf(b.claimants[i]), share);
        }
        held -= b.reward;
        _credit(treasury, rest);
        _close(b, treasury, 0);
        emit Defaulted(bountyId, n);
    }

    function _payJurors(uint256 fee, address[] calldata winners) private {
        held -= fee;
        (uint256 share, uint256 rest) = EvenSplit.split(fee, winners.length);
        for (uint256 i; i < winners.length; ++i) {
            _credit(winners[i], share);
        }
        _credit(treasury, rest);
    }
}
