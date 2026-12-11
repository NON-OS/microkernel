// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Test} from "forge-std/Test.sol";
import {INoxJury} from "../../src/interfaces/INoxJury.sol";

/// @notice Lets a verdict's appeal window pass unappealed and finalizes it,
/// for the tests that judge a subject and go on with its outcome.
abstract contract AppealWait is Test {
    function settleAppeal(INoxJury jury, bytes32 juryId) internal {
        INoxJury.Decision memory d = jury.decisionOf(juryId);
        if (d.state != INoxJury.DecisionState.Appealable) return;
        vm.warp(d.appealEnd);
        jury.finalize(juryId);
    }
}
