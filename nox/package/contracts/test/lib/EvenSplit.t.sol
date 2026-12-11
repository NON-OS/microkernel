// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {EvenSplit} from "../../src/lib/EvenSplit.sol";

/// @notice The split every jury, keeper and claimant payment goes through.
/// Fuzzed over every amount width, not proven: halmos did not finish the
/// division even for 64-bit amounts.
contract EvenSplitTest is Test {
    function testFuzz_anEvenSplitLosesAndMakesNothing(uint256 total, uint256 n) public pure {
        n = bound(n, 0, 64);
        (uint256 each, uint256 rest) = EvenSplit.split(total, n);
        if (n == 0) {
            assertEq(each, 0);
            assertEq(rest, total);
            return;
        }
        assertEq(each * n + rest, total, "nothing lost or made");
        assertLt(rest, n, "less than one wei per share is left");
    }

    function test_theEdges() public pure {
        (uint256 each, uint256 rest) = EvenSplit.split(type(uint256).max, 1);
        assertEq(each, type(uint256).max);
        assertEq(rest, 0);
        (each, rest) = EvenSplit.split(4, 5);
        assertEq(each, 0);
        assertEq(rest, 4);
    }
}
