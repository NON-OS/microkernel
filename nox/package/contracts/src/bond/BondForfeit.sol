// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {BondState} from "./BondState.sol";
import {DrawTree} from "../lib/DrawTree.sol";
import {EvenSplit} from "../lib/EvenSplit.sol";

/// @notice The price of a jury seat badly kept: a juror that did not reveal,
/// or revealed other than the verdict, loses part of its bond to the jurors
/// that did (SPEC.md, NoxJury). Unlike a slash, the machine stays.
abstract contract BondForfeit is BondState {
    using DrawTree for DrawTree.Tree;

    /// @dev Only the jury. Takes up to `each` from every loser's free bond,
    /// credits an equal share of the total to every winner, and spreads the
    /// remainder over every active bond. A slashed or exited machine, or
    /// one with no free bond, gives nothing; it never reverts on one.
    function forfeit(bytes32[] calldata losers, uint256 each, address[] calldata winners)
        external
        nonReentrant
        returns (uint256 taken)
    {
        if (msg.sender != jury) revert NotLocker();
        for (uint256 i; i < losers.length; ++i) {
            taken += _take(losers[i], each);
        }
        if (taken == 0) return 0;
        (uint256 share, uint256 rest) = EvenSplit.split(taken, winners.length);
        for (uint256 i; i < winners.length; ++i) {
            credit[winners[i]] += share;
        }
        _distribute(rest);
    }

    function _take(bytes32 machineId, uint256 want) private returns (uint256 amount) {
        Machine storage m = machines[machineId];
        if (m.status != Status.Active && m.status != Status.Exiting) return 0;
        uint256 free = m.bond - m.locked;
        amount = want < free ? want : free;
        if (amount == 0) return 0;
        _harvest(m);
        if (m.status == Status.Active) {
            uint256 w = warming[machineId];
            uint256 cold = amount < w ? amount : w;
            warming[machineId] = w - cold;
            tree.sub(m.slot, amount - cold);
            totalActiveBond -= amount;
        }
        m.bond -= amount;
        totalBonded -= amount;
        _rebase(m);
        emit Forfeited(machineId, amount);
        emit BondChanged(machineId, m.bond, m.locked);
    }
}
