// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice The protocol fee on a settled payment and its three parts
/// (abi/NOX_WORK_V1.md section 8). The parts always sum to the fee.
library FeeSplit {
    uint256 internal constant BPS = 10_000;
    uint256 internal constant MAX_FEE_BPS = 1_000;

    struct Parts {
        uint256 fee;
        uint256 treasury;
        uint256 creators;
        uint256 work;
    }

    function split(uint256 amount, uint256 feeBps) internal pure returns (Parts memory) {
        return parts(amount * feeBps / BPS);
    }

    function parts(uint256 fee) internal pure returns (Parts memory p) {
        p.fee = fee;
        p.treasury = fee / 10;
        p.creators = fee * 2 / 10;
        p.work = fee - p.treasury - p.creators;
    }
}
