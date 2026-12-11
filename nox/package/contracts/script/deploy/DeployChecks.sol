// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {TimelockController} from "@openzeppelin/contracts/governance/TimelockController.sol";
import {DeployConfig} from "./DeployConfig.sol";

interface INoxVersion {
    function noxVersion() external view returns (string memory);
}

/// @notice What must hold before the owner's deployment sends anything
/// (GOVERNANCE.md): the right chain and token, a timelock that really
/// delays and that only the Safe drives, a guardian apart from it, and
/// parameters inside the contracts' own bounds.
library DeployChecks {
    uint256 internal constant MIN_DELAY = 7 days;
    uint16 internal constant MAX_FEE_BPS = 1000;
    string internal constant NOX_VERSION = "NONOS_NOX_MAINNET_V3_1";

    error WrongChain(uint256 expected, uint256 actual);
    error NotAContract(address account);
    error NotNox(address token);
    error TimelockTooFast(uint256 minDelay);
    error SafeCannotDrive(address timelock, address safe);
    error DeployerKeepsARole(address timelock, address deployer);
    error RolesOverlap();
    error ZeroValue(string name);
    error FeeTooHigh(uint16 feeBps);

    function before(DeployConfig.Config memory c, address deployer) internal view {
        if (block.chainid != c.chainId) revert WrongChain(c.chainId, block.chainid);
        _contract(c.nox);
        _contract(c.safe);
        _contract(c.timelock);
        try INoxVersion(c.nox).noxVersion() returns (string memory v) {
            if (keccak256(bytes(v)) != keccak256(bytes(NOX_VERSION))) revert NotNox(c.nox);
        } catch {
            revert NotNox(c.nox);
        }
        _timelock(TimelockController(payable(c.timelock)), c.safe, deployer);
        if (c.guardian == address(0)) revert ZeroValue("guardian");
        if (c.treasury == address(0)) revert ZeroValue("treasury");
        if (c.guardian == c.timelock || c.guardian == deployer || c.treasury == deployer) {
            revert RolesOverlap();
        }
        if (c.minBond == 0) revert ZeroValue("minBond");
        if (c.bondCap == 0) revert ZeroValue("bondCap");
        if (c.settleCap == 0) revert ZeroValue("settleCap");
        if (c.juryFee == 0) revert ZeroValue("juryFee");
        if (c.anchorStake == 0) revert ZeroValue("anchorStake");
        if (c.feeBps > MAX_FEE_BPS) revert FeeTooHigh(c.feeBps);
    }

    /// @dev The delay is the timelock's own; these contracts trust whatever
    /// address they are given, so this is where a short delay is caught.
    function _timelock(TimelockController t, address safe, address deployer) private view {
        uint256 delay = t.getMinDelay();
        if (delay < MIN_DELAY) revert TimelockTooFast(delay);
        bytes32 exec = t.EXECUTOR_ROLE();
        bool executes = t.hasRole(exec, safe) || t.hasRole(exec, address(0));
        if (!t.hasRole(t.PROPOSER_ROLE(), safe) || !executes) {
            revert SafeCannotDrive(address(t), safe);
        }
        bytes32[4] memory roles =
            [t.DEFAULT_ADMIN_ROLE(), t.PROPOSER_ROLE(), t.EXECUTOR_ROLE(), t.CANCELLER_ROLE()];
        for (uint256 i; i < 4; ++i) {
            if (t.hasRole(roles[i], deployer)) revert DeployerKeepsARole(address(t), deployer);
        }
    }

    function _contract(address a) private view {
        if (a.code.length == 0) revert NotAContract(a);
    }
}
