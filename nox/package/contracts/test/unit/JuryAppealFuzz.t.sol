// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {IWorkTypes} from "../../src/interfaces/IWorkTypes.sol";
import {AppealFixture} from "../helpers/AppealFixture.sol";

/// @notice I20 and I21 over random votes on both panels.
contract JuryAppealFuzzTest is AppealFixture {
    function _votes(uint8 bits) private pure returns (uint256[5] memory v) {
        for (uint256 i; i < 5; ++i) {
            v[i] = (bits >> i) & 1;
        }
    }

    /// I21 over random votes on both panels: the jury holds exactly its
    /// deposits and credit, the order ends as the final verdict says, every
    /// seat is released, and NOX is neither made nor lost.
    function testFuzz_anAppealEndsFinalSolventAndUnlocked(uint8 a, uint8 b, bool appealIt) public {
        address[3] memory pots = [address(bond), address(work), address(jury)];
        uint256 before = nox.balanceOf(appellant);
        for (uint256 i; i < 3; ++i) {
            before += nox.balanceOf(pots[i]);
        }
        decide(juryId, _votes(a));
        INoxJury.Panel memory first = jury.panelOf(juryId);
        INoxJury.Panel memory second;
        if (appealIt) {
            bytes32 appealId = _appeal();
            decide(appealId, _votes(b));
            second = jury.panelOf(appealId);
        } else {
            settleAppeal(jury, juryId);
        }
        INoxJury.Decision memory d = jury.decisionOf(juryId);
        assertEq(uint8(d.state), uint8(INoxJury.DecisionState.Final));
        IWorkTypes.OrderState want =
            d.outcome & 1 == 1 ? IWorkTypes.OrderState.Paid : IWorkTypes.OrderState.Refunded;
        assertEq(uint8(_state()), uint8(want));
        for (uint256 i; i < 5; ++i) {
            assertEq(bond.machineOf(first.jurors[i]).locked, 0);
            if (appealIt) assertEq(bond.machineOf(second.jurors[i]).locked, 0);
        }
        _solvent();
        uint256 after_ = nox.balanceOf(appellant);
        for (uint256 i; i < 3; ++i) {
            after_ += nox.balanceOf(pots[i]);
        }
        assertEq(after_, before);
    }
}
