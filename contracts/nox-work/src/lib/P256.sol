// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice ECDSA P-256 verification through the P256VERIFY precompile
/// (EIP-7951, address 0x100, live on mainnet since Fusaka).
library P256 {
    address internal constant VERIFIER = address(0x100);

    /// @dev The precompile answers one word equal to 1 for a valid signature
    /// and empty output for anything else, including malformed input.
    function verify(bytes32 digest, bytes32 r, bytes32 s, bytes32 x, bytes32 y)
        internal
        view
        returns (bool)
    {
        (bool ok, bytes memory ret) = VERIFIER.staticcall(abi.encode(digest, r, s, x, y));
        return ok && ret.length == 32 && abi.decode(ret, (uint256)) == 1;
    }
}
