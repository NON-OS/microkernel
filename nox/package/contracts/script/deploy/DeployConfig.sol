// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Vm} from "forge-std/Vm.sol";

/// @notice What the deployer chooses for a deployment, read from the
/// environment (spec/DEPLOY.md lists each variable). Nothing has a default:
/// a variable left unset stops the script before anything is sent.
library DeployConfig {
    struct Config {
        uint256 chainId;
        address nox;
        address safe;
        address timelock;
        address guardian;
        address treasury;
        uint256 minBond;
        uint256 bondCap;
        uint256 settleCap;
        uint16 feeBps;
        uint256 juryFee;
        uint256 anchorStake;
    }

    error FeeOutOfRange(uint256 feeBps);

    function fromEnv(Vm vm) internal view returns (Config memory c) {
        c.chainId = vm.envUint("NOX_CHAIN_ID");
        c.nox = vm.envAddress("NOX_TOKEN");
        c.safe = vm.envAddress("NOX_SAFE");
        c.timelock = vm.envAddress("NOX_TIMELOCK");
        c.guardian = vm.envAddress("NOX_GUARDIAN");
        c.treasury = vm.envAddress("NOX_TREASURY");
        c.minBond = vm.envUint("NOX_MIN_BOND");
        c.bondCap = vm.envUint("NOX_BOND_CAP");
        c.settleCap = vm.envUint("NOX_SETTLE_CAP");
        uint256 fee = vm.envUint("NOX_FEE_BPS");
        if (fee > type(uint16).max) revert FeeOutOfRange(fee);
        // forge-lint: disable-next-line(unsafe-typecast)
        c.feeBps = uint16(fee);
        c.juryFee = vm.envUint("NOX_JURY_FEE");
        c.anchorStake = vm.envUint("NOX_ANCHOR_STAKE");
    }
}
