// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {JuryAppeal} from "./JuryAppeal.sol";

/// @notice Turning revealed votes into a verdict. Bit i of the outcome is
/// set when at least three revealed votes set it; the jurors whose vote
/// equals the outcome are reported to the contract that opened the panel,
/// and the others forfeit their seat locks to them.
abstract contract JuryResolve is JuryAppeal {
    function resolve(bytes32 juryId) external {
        Panel storage p = _panel(juryId);
        if (p.state != PanelState.Drawn) revert WrongState();
        uint8 count = _popcount(p.revealed);
        if (block.timestamp < p.revealEnd && count < SIZE) revert TooEarly();
        if (count < MAJORITY) {
            _settleSeats(juryId, p, false, 0);
            if (p.round == 0) return _reopen(juryId, p);
            return _fail(juryId, p);
        }
        uint256 outcome = _outcome(p);
        p.state = PanelState.Resolved;
        (address[] memory winners,) = _split(p, true, outcome);
        // forge-lint: disable-next-line(unsafe-typecast)
        emit Verdict(juryId, outcome, uint8(winners.length));
        _decide(juryId, outcome, winners);
    }

    /// @dev Seats are already settled when a drawn panel fails; a panel
    /// that could not seat five releases the seats it took.
    function _fail(bytes32 juryId, Panel storage p) internal override {
        if (p.state == PanelState.Open) _unseat(p);
        p.state = PanelState.Failed;
        emit JuryFailed(juryId);
        _report(juryId, true);
    }

    function _outcome(Panel storage p) private view returns (uint256 outcome) {
        for (uint256 b; b < BITS; ++b) {
            uint8 set = 0;
            for (uint256 i; i < SIZE; ++i) {
                if (p.revealed & (1 << i) != 0 && (p.votes[i] >> b) & 1 != 0) ++set;
            }
            if (set >= MAJORITY) outcome |= 1 << b;
        }
    }

    function _popcount(uint8 x) private pure returns (uint8 c) {
        for (; x != 0; x &= x - 1) {
            ++c;
        }
    }
}
