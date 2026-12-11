// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice The two governance roles of abi/NOX_WORK_V1.md: a timelock that
/// changes parameters, and a guardian that can only stop new inflows. Only
/// the timelock lifts a pause. Neither role reaches a balance.
abstract contract Guarded {
    address public immutable timelock;
    address public immutable guardian;
    bool public paused;

    event Paused(address indexed by);
    event Unpaused();

    error NotTimelock();
    error NotGuardian();
    error IsPaused();
    error ZeroAddress();

    constructor(address timelock_, address guardian_) {
        if (timelock_ == address(0) || guardian_ == address(0)) revert ZeroAddress();
        timelock = timelock_;
        guardian = guardian_;
    }

    modifier onlyTimelock() {
        if (msg.sender != timelock) revert NotTimelock();
        _;
    }

    modifier onlyGuard() {
        if (msg.sender != timelock && msg.sender != guardian) revert NotGuardian();
        _;
    }

    modifier whenNotPaused() {
        if (paused) revert IsPaused();
        _;
    }

    function pause() external onlyGuard {
        paused = true;
        emit Paused(msg.sender);
    }

    function unpause() external onlyTimelock {
        paused = false;
        emit Unpaused();
    }
}
