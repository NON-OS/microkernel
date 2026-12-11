// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IERC20Errors} from "@openzeppelin/contracts/interfaces/draft-IERC6093.sol";
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {INoxMachineBondTypes} from "../../src/interfaces/INoxMachineBondTypes.sol";
import {IWorkTypes} from "../../src/interfaces/IWorkTypes.sol";
import {AppealFixture} from "../helpers/AppealFixture.sol";

/// @notice I21 and SPEC.md, NoxJury appeal: a verdict waits out its window,
/// an appeal draws five fresh jurors whose verdict is final, and the
/// deposit and the seats answer for who was wrong.
contract JuryAppealTest is AppealFixture {
    function test_theClientHearsTheVerdictOnlyAfterTheWindow() public {
        decide(juryId, [uint256(1), 1, 1, 1, 1]);
        assertEq(uint8(_state()), uint8(IWorkTypes.OrderState.Contested));
        vm.expectRevert(INoxJury.TooEarly.selector);
        jury.finalize(juryId);
        vm.warp(jury.decisionOf(juryId).appealEnd);
        vm.expectRevert(INoxJury.TooLate.selector);
        _appeal();
        jury.finalize(juryId);
        assertEq(uint8(_state()), uint8(IWorkTypes.OrderState.Paid));
        vm.expectRevert(INoxJury.WrongState.selector);
        jury.finalize(juryId);
    }

    function test_anUpheldVerdictPaysTheDepositToTheSecondMajority() public {
        decide(juryId, [uint256(1), 1, 1, 1, 1]);
        INoxJury.Panel memory first = jury.panelOf(juryId);
        assertEq(bond.machineOf(first.jurors[0]).locked, bond.seatLock(), "held through the window");
        bytes32 appealId = _appeal();
        _solvent();
        vm.expectRevert(INoxJury.WrongState.selector);
        _appeal();
        decide(appealId, [uint256(1), 1, 1, 1, 0]);
        INoxJury.Panel memory second = jury.panelOf(appealId);
        for (uint256 i; i < 5; ++i) {
            for (uint256 j; j < 5; ++j) {
                assertTrue(second.jurors[i] != first.jurors[j], "five fresh jurors");
            }
        }
        assertEq(uint8(_state()), uint8(IWorkTypes.OrderState.Paid));
        assertEq(jury.credit(bond.ownerOf(second.jurors[0])), deposit / 4);
        assertEq(jury.credit(appellant), 0);
        assertEq(bond.machineOf(first.jurors[0]).bond, MIN_BOND, "the first majority keeps");
        assertEq(bond.machineOf(first.jurors[0]).locked, 0);
        assertEq(bond.machineOf(second.jurors[4]).bond, MIN_BOND - bond.seatLock());
        _solvent();
    }

    function test_aReversalRefundsTheAppellantAndChargesTheFirstMajority() public {
        decide(juryId, [uint256(1), 1, 1, 0, 0]);
        INoxJury.Panel memory first = jury.panelOf(juryId);
        uint256 seat = bond.seatLock();
        bytes32 appealId = _appeal();
        decide(appealId, all(0));
        assertEq(uint8(_state()), uint8(IWorkTypes.OrderState.Refunded));
        assertEq(
            uint8(bond.machineOf(seller.machineId).status),
            uint8(INoxMachineBondTypes.Status.Slashed)
        );
        assertEq(jury.credit(appellant), deposit);
        for (uint256 i; i < 3; ++i) {
            assertEq(bond.machineOf(first.jurors[i]).bond, MIN_BOND - seat, "the first majority");
        }
        for (uint256 i = 3; i < 5; ++i) {
            assertEq(bond.machineOf(first.jurors[i]).bond, MIN_BOND, "the first minority was right");
            assertGe(bond.credit(bond.ownerOf(first.jurors[i])), 3 * seat / 2);
        }
        INoxJury.Decision memory d = jury.decisionOf(juryId);
        assertEq(d.outcome, 0);
        assertEq(uint8(d.state), uint8(INoxJury.DecisionState.Final));
        vm.prank(appellant);
        jury.withdrawCredit(appellant);
        assertEq(nox.balanceOf(appellant), deposit);
        _solvent();
    }

    function test_aSilentAppealPanelLeavesTheFirstVerdictAndRefunds() public {
        decide(juryId, [uint256(1), 1, 1, 1, 1]);
        bytes32 appealId = _appeal();
        decide(appealId, [uint256(0), 0, ABSENT, ABSENT, ABSENT]);
        assertEq(uint8(jury.panelOf(appealId).state), uint8(INoxJury.PanelState.Failed));
        assertEq(uint8(_state()), uint8(IWorkTypes.OrderState.Paid));
        assertEq(jury.credit(appellant), deposit);
        _solvent();
    }

    function test_aFailedPanelIsNotAppealable() public {
        decide(juryId, [uint256(1), ABSENT, ABSENT, ABSENT, ABSENT]);
        decide(juryId, [uint256(1), ABSENT, ABSENT, ABSENT, ABSENT]);
        assertEq(uint8(_state()), uint8(IWorkTypes.OrderState.Refunded));
        vm.expectRevert(INoxJury.WrongState.selector);
        _appeal();
    }

    function test_nothingToWithdrawIsRefused() public {
        vm.expectRevert(INoxJury.NothingToWithdraw.selector);
        jury.withdrawCredit(address(this));
    }

    /// The jury has no zero-address check: the token refuses the transfer
    /// (on the fork, the live token, test_anAppealReversesAVerdictOnTheLiveToken),
    /// and a credit sent nowhere stays to be withdrawn.
    function test_creditSentToTheZeroAddressStays() public {
        decide(juryId, [uint256(1), 1, 1, 0, 0]);
        decide(_appeal(), all(0));
        vm.prank(appellant);
        vm.expectRevert(
            abi.encodeWithSelector(IERC20Errors.ERC20InvalidReceiver.selector, address(0))
        );
        jury.withdrawCredit(address(0));
        assertEq(jury.credit(appellant), deposit);
        _solvent();
    }
}
