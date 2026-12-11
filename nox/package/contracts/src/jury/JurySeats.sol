// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {JuryVotes} from "./JuryVotes.sol";

/// @notice Charging the jurors who did not keep their seats: every juror
/// that did not reveal, or, once a verdict is final, revealed other than
/// it, forfeits its seat lock to the jurors of its panel that did.
abstract contract JurySeats is JuryVotes {
    /// @dev Releases the panel's seats, then charges them. With `decided`,
    /// a juror keeps its seat by revealing `outcome`; without, by
    /// revealing at all. Returns the keepers' owners.
    function _settleSeats(bytes32 juryId, Panel storage p, bool decided, uint256 outcome)
        internal
        returns (address[] memory keepers)
    {
        _unseat(p);
        bytes32[] memory losers;
        (keepers, losers) = _split(p, decided, outcome);
        if (losers.length == 0) return keepers;
        uint256 taken = bond.forfeit(losers, p.seat, keepers);
        emit SeatsForfeited(juryId, losers, taken);
    }

    function _split(Panel storage p, bool decided, uint256 outcome)
        internal
        view
        returns (address[] memory keepers, bytes32[] memory losers)
    {
        uint256 kept;
        for (uint256 i; i < SIZE; ++i) {
            if (_kept(p, i, decided, outcome)) ++kept;
        }
        keepers = new address[](kept);
        losers = new bytes32[](SIZE - kept);
        (uint256 k, uint256 l) = (0, 0);
        for (uint256 i; i < SIZE; ++i) {
            if (_kept(p, i, decided, outcome)) keepers[k++] = bond.ownerOf(p.jurors[i]);
            else losers[l++] = p.jurors[i];
        }
    }

    function _kept(Panel storage p, uint256 i, bool decided, uint256 outcome)
        private
        view
        returns (bool)
    {
        if (p.revealed & (1 << i) == 0) return false;
        return !decided || p.votes[i] & ((1 << BITS) - 1) == outcome;
    }
}
