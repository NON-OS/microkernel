// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {BondState} from "./BondState.sol";
import {DrawTree} from "../lib/DrawTree.sol";

/// @notice Locking bond behind what a machine signs, on behalf of the
/// settlement and the jury, and the views they draw and judge with.
abstract contract BondLocks is BondState {
    using DrawTree for DrawTree.Tree;

    modifier onlyLocker() {
        if (msg.sender != settlement && msg.sender != jury) revert NotLocker();
        _;
    }

    function lock(bytes32 machineId, uint256 amount) external onlyLocker {
        Machine storage m = _machine(machineId);
        if (!_eligible(m)) revert NotActive(machineId);
        uint256 free = m.bond - m.locked;
        if (free < amount) revert InsufficientFreeBond(free, amount);
        m.locked += amount;
        emit BondChanged(machineId, m.bond, m.locked);
    }

    /// @dev A slash already voided every lock, so unlocking after one is a
    /// no-op rather than an error the caller must special-case.
    function unlock(bytes32 machineId, uint256 amount) external onlyLocker {
        Machine storage m = _machine(machineId);
        if (m.status == Status.Slashed) return;
        m.locked -= amount;
        emit BondChanged(machineId, m.bond, m.locked);
    }

    function machineOf(bytes32 machineId) external view returns (Machine memory) {
        return machines[machineId];
    }

    function isActive(bytes32 machineId) public view returns (bool) {
        return _eligible(machines[machineId]);
    }

    function freeBond(bytes32 machineId) external view returns (uint256) {
        Machine storage m = machines[machineId];
        return m.bond - m.locked;
    }

    function ownerOf(bytes32 machineId) external view returns (address) {
        return _machine(machineId).owner;
    }

    function operatorOf(bytes32 machineId) external view returns (address) {
        return _machine(machineId).operator;
    }

    function seatLock() external view returns (uint256) {
        return minBond / 10;
    }

    function drawWeight() external view returns (uint256) {
        return tree.total;
    }

    function sample(uint256 target) external view returns (bytes32) {
        return machineAtSlot[uint32(tree.find(target))];
    }

    function pendingRewards(bytes32 machineId) external view returns (uint256) {
        return _pending(machines[machineId]);
    }

    function _eligible(Machine storage m) internal view returns (bool) {
        return m.status == Status.Active && _live(m.release);
    }
}
