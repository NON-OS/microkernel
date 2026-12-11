// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {ERC20} from "@openzeppelin/contracts/token/ERC20/ERC20.sol";

/// @notice A plain ERC-20 standing in for NOX in unit tests, with the one
/// V3_1 rule the contracts must respect everywhere: a zero-amount transfer
/// reverts. The fork suite runs the same flows on the real token.
contract MockNox is ERC20 {
    error ZeroTransfer();

    constructor() ERC20("NONOS", "NOX") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }

    function _update(address from, address to, uint256 value) internal virtual override {
        if (value == 0) revert ZeroTransfer();
        super._update(from, to, value);
    }
}

/// @notice A token that keeps a 3% fee on every transfer, as NOX does
/// between non-exempt addresses, to prove pulls refuse a short arrival.
contract FeeNox is ERC20 {
    constructor() ERC20("NONOS", "NOX") {}

    function mint(address to, uint256 amount) external {
        _mint(to, amount);
    }

    function _update(address from, address to, uint256 value) internal override {
        if (from == address(0) || to == address(0)) return super._update(from, to, value);
        uint256 fee = value * 300 / 10_000;
        super._update(from, address(0xFEE), fee);
        super._update(from, to, value - fee);
    }
}
