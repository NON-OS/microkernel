// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20} from "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import {SafeERC20} from "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";

/// @notice Moving NOX in and out under the V3_1 token's rules: a pull must
/// arrive whole (the contract must be fee exempt), and nothing ever sends
/// zero, which the token refuses between non-exempt addresses.
library NoxFlow {
    using SafeERC20 for IERC20;

    error ZeroAmount();
    error FeeCharged(uint256 asked, uint256 arrived);

    function pull(IERC20 nox, address from, uint256 amount) internal {
        if (amount == 0) revert ZeroAmount();
        uint256 before = nox.balanceOf(address(this));
        nox.safeTransferFrom(from, address(this), amount);
        uint256 arrived = nox.balanceOf(address(this)) - before;
        if (arrived != amount) revert FeeCharged(amount, arrived);
    }

    function send(IERC20 nox, address to, uint256 amount) internal {
        if (amount == 0) revert ZeroAmount();
        nox.safeTransfer(to, amount);
    }
}
