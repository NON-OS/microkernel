// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {BondState} from "./BondState.sol";
import {NoxFlow} from "../lib/NoxFlow.sol";

/// @notice Growing a bond, leaving after the 21-day exit, and pulling
/// credit. Exits and withdrawals never pause.
abstract contract BondExit is BondState {
    function topUpBond(bytes32 machineId, uint256 amount) external nonReentrant whenNotPaused {
        Machine storage m = _machine(machineId);
        if (msg.sender != m.owner && msg.sender != m.operator) revert NotOwner();
        if (m.status != Status.Active) revert NotActive(machineId);
        _withinCap(amount);
        _touch(machineId);
        _harvest(m);
        m.bond += amount;
        totalBonded += amount;
        _weighIn(machineId, amount);
        _rebase(m);
        _sync(machineId);
        NoxFlow.pull(nox, msg.sender, amount);
        emit BondChanged(machineId, m.bond, m.locked);
    }

    /// @dev Anyone may move a machine's warmed bond into the draw tree.
    function warm(bytes32 machineId) external {
        Machine storage m = _machine(machineId);
        if (m.status != Status.Active) revert NotActive(machineId);
        uint256 w = warming[machineId];
        if (w == 0) revert NothingWarming(machineId);
        if (block.timestamp < warmAt[machineId]) revert NotWarm(warmAt[machineId]);
        warming[machineId] = 0;
        _sync(machineId);
        emit Warmed(machineId, w);
    }

    function requestExit(bytes32 machineId) external {
        Machine storage m = _machine(machineId);
        if (msg.sender != m.owner) revert NotOwner();
        if (m.status != Status.Active) revert NotActive(machineId);
        _touch(machineId);
        _harvest(m);
        _weighOut(machineId, m);
        m.status = Status.Exiting;
        m.exitAt = uint64(block.timestamp) + EXIT_DELAY;
        _sync(machineId);
        _rebase(m);
        emit ExitRequested(machineId, m.exitAt);
    }

    /// @dev The bond becomes the owner's credit; the machine is closed for
    /// good, so its attestation history can never be reused.
    function withdrawBond(bytes32 machineId) external {
        Machine storage m = _machine(machineId);
        if (msg.sender != m.owner) revert NotOwner();
        if (m.status != Status.Exiting) revert NotActive(machineId);
        if (block.timestamp < m.exitAt) revert ExitPending(m.exitAt);
        if (m.locked != 0) revert StillLocked(m.locked);
        if (owing[machineId] != 0) revert StillOwed(machineId);
        _touch(machineId);
        uint256 amount = m.bond;
        m.bond = 0;
        m.status = Status.Closed;
        totalBonded -= amount;
        credit[m.owner] += amount;
        emit BondWithdrawn(machineId, m.owner, amount);
    }

    function claimRewards(bytes32 machineId) external {
        Machine storage m = _machine(machineId);
        _harvest(m);
        _rebase(m);
    }

    function withdrawCredit(address to) external nonReentrant {
        if (to == address(0)) revert ZeroAddress();
        uint256 amount = credit[msg.sender];
        if (amount == 0) revert NothingToWithdraw();
        credit[msg.sender] = 0;
        NoxFlow.send(nox, to, amount);
        emit CreditWithdrawn(msg.sender, to, amount);
    }
}
