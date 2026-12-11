// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice One amount in equal shares: every contract that pays a jury, a
/// panel's keepers or a bounty's claimants splits through this, so the
/// shares and what is left always add back to the amount
/// (testFuzz_anEvenSplitLosesAndMakesNothing).
library EvenSplit {
    /// @dev `total` in `n` equal shares and what is left over, which is
    /// less than `n`; with no one to share it, no share and all of it left.
    function split(uint256 total, uint256 n) internal pure returns (uint256 each, uint256 rest) {
        if (n == 0) return (0, total);
        each = total / n;
        rest = total - each * n;
    }
}
