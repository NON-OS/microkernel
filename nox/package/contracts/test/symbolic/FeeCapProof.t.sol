// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {FeeSplit} from "../../src/lib/FeeSplit.sol";

/// @notice INVARIANTS.md I5, the cap itself, over the compiled code: under
/// the 1000 bps cap a fee is never more than a tenth of what it is taken
/// from. Its own contract, apart from SymbolicTest, because z3 (halmos's
/// default) does not finish the division and bitwuzla does: tools/check.sh
/// runs it with `--solver bitwuzla`, 140 s on x86_64 (Intel Xeon @ 2.10GHz)
/// with halmos 0.3.3. Here the amount is every 64-bit value (a 96-bit run
/// did not finish in 600 s); tools/fee_cap_proof.py proves the same claim
/// for every amount, on the integers the checked arithmetic computes.
contract FeeCapProof is Test {
    function check_theFeeIsAtMostATenthUnderTheCap(uint64 amount, uint16 feeBps) public pure {
        vm.assume(feeBps <= FeeSplit.MAX_FEE_BPS);
        assert(FeeSplit.split(amount, feeBps).fee * 10 <= amount);
    }
}
