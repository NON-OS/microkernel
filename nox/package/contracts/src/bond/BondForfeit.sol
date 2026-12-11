// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {BondState} from "./BondState.sol";
import {EvenSplit} from "../lib/EvenSplit.sol";

/// @notice The price of a jury seat badly kept: a juror that did not reveal,
/// or revealed other than the verdict, loses part of its bond to the jurors
/// that did (SPEC.md, NoxJury). Unlike a slash, the machine stays.
abstract contract BondForfeit is BondState {
    /// @dev Only the jury. Takes the seat of `each` from every loser: the
    /// part locked now, and the part still owed as debt taken when its bond
    /// frees (review J1). Credits an equal share of what is taken now to
    /// every winner and spreads the remainder over every active bond. A
    /// slashed or closed machine gives nothing; it never reverts on one.
    /// The seats of the losers are released here, not by unseat.
    function forfeit(bytes32[] calldata losers, uint256 each, address[] calldata winners)
        external
        nonReentrant
        returns (uint256 taken)
    {
        if (msg.sender != jury) revert NotLocker();
        for (uint256 i; i < losers.length; ++i) {
            taken += _forfeitSeat(losers[i], each);
        }
        if (taken == 0) return 0;
        (uint256 share, uint256 rest) = EvenSplit.split(taken, winners.length);
        for (uint256 i; i < winners.length; ++i) {
            credit[winners[i]] += share;
        }
        _distribute(rest);
    }

    /// @dev A lost seat: the part of it locked is taken now, the part still
    /// owed becomes debt, taken from whatever bond frees later (_settle).
    function _forfeitSeat(bytes32 machineId, uint256 seat) private returns (uint256) {
        Machine storage m = machines[machineId];
        if (m.status != Status.Active && m.status != Status.Exiting) return 0;
        _touch(machineId);
        uint256 owed = _seatOwed(machineId);
        uint256 fromOwed = owed < seat ? owed : seat;
        uint256 rest = seat - fromOwed;
        uint256 held = rest < m.locked ? rest : m.locked;
        _setOwing(machineId, owed - fromOwed, _seatDebt(machineId) + fromOwed);
        m.locked -= held;
        if (held != 0) _cut(machineId, held);
        uint256 taken = _settle(machineId);
        _sync(machineId);
        return held + taken;
    }
}
