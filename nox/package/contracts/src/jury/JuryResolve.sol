// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IVerdictSink} from "../interfaces/INoxJury.sol";
import {JuryVotes} from "./JuryVotes.sol";

/// @notice Turning revealed votes into a verdict. Bit i of the outcome is
/// set when at least three revealed votes set it; the jurors whose vote
/// equals the outcome are reported to the contract that opened the panel.
abstract contract JuryResolve is JuryVotes {
    function resolve(bytes32 juryId) external {
        Panel storage p = _panel(juryId);
        if (p.state != PanelState.Drawn) revert WrongState();
        uint8 count = _popcount(p.revealed);
        if (block.timestamp < p.revealEnd && count < SIZE) revert TooEarly();
        if (count < MAJORITY) {
            if (p.round == 0) return _reopen(p);
            return _fail(juryId, p);
        }
        uint256 outcome = _outcome(p);
        uint8 n;
        for (uint256 i; i < SIZE; ++i) {
            if (_agrees(p, i, outcome)) ++n;
        }
        address[] memory winners = new address[](n);
        uint256 w;
        for (uint256 i; i < SIZE; ++i) {
            if (_agrees(p, i, outcome)) winners[w++] = bond.ownerOf(p.jurors[i]);
        }
        p.state = PanelState.Resolved;
        _unseat(p);
        emit Verdict(juryId, outcome, n);
        IVerdictSink(clientOf[juryId]).onVerdict(juryId, outcome, false, winners);
    }

    function _fail(bytes32 juryId, Panel storage p) internal override {
        p.state = PanelState.Failed;
        _unseat(p);
        emit JuryFailed(juryId);
        IVerdictSink(clientOf[juryId]).onVerdict(juryId, 0, true, new address[](0));
    }

    function _outcome(Panel storage p) private view returns (uint256 outcome) {
        for (uint256 b; b < BITS; ++b) {
            uint8 set;
            for (uint256 i; i < SIZE; ++i) {
                if (p.revealed & (1 << i) != 0 && (p.votes[i] >> b) & 1 != 0) ++set;
            }
            if (set >= MAJORITY) outcome |= 1 << b;
        }
    }

    function _agrees(Panel storage p, uint256 i, uint256 outcome) private view returns (bool) {
        return p.revealed & (1 << i) != 0 && p.votes[i] & ((1 << BITS) - 1) == outcome;
    }

    function _popcount(uint8 x) private pure returns (uint8 c) {
        for (; x != 0; x &= x - 1) {
            ++c;
        }
    }
}
