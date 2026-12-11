// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {MockNox} from "./MockNox.sol";

/// @notice What a hostile token could do that NOX does not: hand control to
/// the recipient in the middle of a transfer.
interface IPoke {
    function poke() external;
}

contract ReentrantNox is MockNox {
    address public hooked;

    function hook(address recipient) external {
        hooked = recipient;
    }

    function _update(address from, address to, uint256 value) internal override {
        super._update(from, to, value);
        if (to == hooked && from != address(0)) IPoke(to).poke();
    }
}

/// @notice A payee that, on being paid, tries once to withdraw again.
contract Reenterer is IPoke {
    address public target;
    bytes public again;
    bool public tried;
    bool public succeeded;

    function aim(address target_, bytes calldata again_) external {
        (target, again) = (target_, again_);
    }

    function poke() external {
        if (tried) return;
        tried = true;
        (succeeded,) = target.call(again);
    }
}
