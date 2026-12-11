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
        if (!_locker(msg.sender)) revert NotLocker();
        _;
    }

    /// @dev `amount` may not exceed the bond neither locked nor owed to a
    /// jury seat.
    function lock(bytes32 machineId, uint256 amount) external onlyLocker {
        Machine storage m = _machine(machineId);
        if (!_eligible(m)) revert NotActive(machineId);
        uint256 free = _freeNow(machineId);
        if (free < amount) revert InsufficientFreeBond(free, amount);
        _touch(machineId);
        m.locked += amount;
        _sync(machineId);
        emit BondChanged(machineId, m.bond, m.locked);
    }

    /// @dev A slash already voided every lock, so unlocking after one is a
    /// no-op rather than an error the caller must special-case. The bond
    /// that frees pays first what the machine owes its jury seats.
    function unlock(bytes32 machineId, uint256 amount) external nonReentrant onlyLocker {
        Machine storage m = _machine(machineId);
        if (m.status == Status.Slashed) return;
        _touch(machineId);
        m.locked -= amount;
        _sync(machineId);
        emit BondChanged(machineId, m.bond, m.locked);
        uint256 taken = _settle(machineId);
        if (taken != 0) _distribute(taken);
    }

    /// @dev Only the jury (review J1): reserves `amount` against the bond as
    /// it stood when the epoch began, locks what is free of it now, and
    /// records the rest as owed, paid first from any bond that frees later.
    function seat(bytes32 machineId, uint256 amount) external nonReentrant {
        if (msg.sender != jury) revert NotLocker();
        if (!_drawable(machineId, amount)) revert NotDrawable(machineId);
        _reserve(machineId, amount);
        uint256 free = _freeNow(machineId);
        uint256 held = amount < free ? amount : free;
        _setOwing(machineId, _seatOwed(machineId) + amount - held, _seatDebt(machineId));
        Machine storage m = machines[machineId];
        m.locked += held;
        _sync(machineId);
        emit BondChanged(machineId, m.bond, m.locked);
    }

    /// @dev Only the jury: releases a seat of `amount`, what is still owed
    /// on it first, then its lock; the bond that frees then pays other seats
    /// owed. Nothing for a slashed or unknown machine.
    function unseat(bytes32 machineId, uint256 amount) external nonReentrant {
        if (msg.sender != jury) revert NotLocker();
        Machine storage m = machines[machineId];
        if (m.status == Status.Slashed || m.status == Status.None) return;
        _touch(machineId);
        uint256 owed = _seatOwed(machineId);
        uint256 fromOwed = owed < amount ? owed : amount;
        _setOwing(machineId, owed - fromOwed, _seatDebt(machineId));
        m.locked -= amount - fromOwed;
        _sync(machineId);
        emit BondChanged(machineId, m.bond, m.locked);
        uint256 taken = _settle(machineId);
        if (taken != 0) _distribute(taken);
    }

    /// @dev Anyone: pays what a machine owes its seats from its free bond,
    /// then takes its debt from forfeited seats and spreads it.
    function settleOwing(bytes32 machineId) external nonReentrant {
        uint256 taken = _settle(machineId);
        if (taken != 0) _distribute(taken);
    }

    function drawable(bytes32 machineId, uint256 amount) external view returns (bool) {
        return _drawable(machineId, amount);
    }

    function owingOf(bytes32 machineId) external view returns (uint256 owed, uint256 debt) {
        return (_seatOwed(machineId), _seatDebt(machineId));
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

    /// @return The machines with draw weight when the epoch began, less
    /// every one that lost it since (J2).
    function drawCount() public view returns (uint256) {
        uint256 a = tree.startCount();
        uint256 d = tree.epochDowns();
        return a > d ? a - d : 0;
    }

    function juryReady() external view returns (bool) {
        return drawCount() >= MIN_JURY_MACHINES;
    }

    /// @notice Brings the draw weight of a machine, and the jury count, to
    /// what they should be now: zero once its release stops counting (J2).
    function prune(bytes32 machineId) external {
        _sync(machineId);
    }

    function drawWeight() external view returns (uint256) {
        return tree.startTotal();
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
