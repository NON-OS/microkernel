// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {Vm} from "forge-std/Vm.sol";
import {INoxJury} from "../../src/interfaces/INoxJury.sol";
import {AppealFixture} from "../helpers/AppealFixture.sol";

/// @notice The jury's logs through a draw, a vote, a verdict, an appeal and
/// a failure, each compared topic by topic and field by field with the
/// state the call left. Recorded, not expected, because the jurors drawn
/// and an appeal's id are known only once the call has run.
contract JuryEventsTest is AppealFixture {
    /// @dev The one log `sig` the jury left in `logs`.
    function _one(Vm.Log[] memory logs, bytes32 sig) private view returns (Vm.Log memory l) {
        uint256 n;
        for (uint256 i; i < logs.length; ++i) {
            if (logs[i].emitter == address(jury) && logs[i].topics[0] == sig) {
                (l, n) = (logs[i], n + 1);
            }
        }
        assertEq(n, 1, "exactly one such log");
    }

    function _count(Vm.Log[] memory logs, bytes32 sig) private view returns (uint256 n) {
        for (uint256 i; i < logs.length; ++i) {
            if (logs[i].emitter == address(jury) && logs[i].topics[0] == sig) ++n;
        }
    }

    function _seatOf(INoxJury.Panel memory p, bytes32 m) private pure returns (uint256 i) {
        while (p.jurors[i] != m) ++i;
    }

    function test_aDrawVoteVerdictAndFinalAreLogged() public {
        vm.roll(block.number + 6);
        vm.recordLogs();
        jury.draw(juryId);
        INoxJury.Panel memory p = jury.panelOf(juryId);
        Vm.Log memory l = _one(vm.getRecordedLogs(), INoxJury.JuryDrawn.selector);
        assertEq(l.topics[1], juryId);
        assertEq(l.data, abi.encode(p.jurors));
        vm.recordLogs();
        voteOn(juryId, [uint256(1), 1, 1, 0, 0]);
        Vm.Log[] memory logs = vm.getRecordedLogs();
        assertEq(_count(logs, INoxJury.VoteCommitted.selector), 5);
        assertEq(_count(logs, INoxJury.VoteRevealed.selector), 5);
        for (uint256 i; i < logs.length; ++i) {
            if (logs[i].topics[0] != INoxJury.VoteRevealed.selector) continue;
            assertEq(logs[i].topics[1], juryId);
            uint256 seat = _seatOf(p, logs[i].topics[2]);
            assertEq(logs[i].data, abi.encode(seat < 3 ? 1 : 0), "each juror's vote");
        }
        assertEq(_one(logs, INoxJury.Verdict.selector).data, abi.encode(uint256(1), uint8(3)));
        INoxJury.Decision memory d = jury.decisionOf(juryId);
        assertEq(_one(logs, INoxJury.Decided.selector).data, abi.encode(uint256(1), d.appealEnd));
        vm.warp(d.appealEnd);
        vm.recordLogs();
        jury.finalize(juryId);
        logs = vm.getRecordedLogs();
        bytes32[] memory losers = new bytes32[](2);
        (losers[0], losers[1]) = (p.jurors[3], p.jurors[4]);
        l = _one(logs, INoxJury.SeatsForfeited.selector);
        assertEq(l.topics[1], juryId);
        assertEq(l.data, abi.encode(losers, 2 * bond.seatLock()));
        l = _one(logs, INoxJury.VerdictFinal.selector);
        assertEq(l.topics[1], juryId);
        assertEq(l.data, abi.encode(uint256(1), false));
    }

    function test_anAppealAndItsReversalAreLogged() public {
        decide(juryId, [uint256(1), 1, 1, 0, 0]);
        vm.recordLogs();
        bytes32 appealId = _appeal();
        Vm.Log[] memory logs = vm.getRecordedLogs();
        Vm.Log memory l = _one(logs, INoxJury.Appealed.selector);
        (bytes32 a, bytes32 b) = (l.topics[1], l.topics[2]);
        assertEq(a, juryId);
        assertEq(b, appealId);
        assertEq(l.data, abi.encode(appellant, deposit));
        l = _one(logs, INoxJury.JuryOpened.selector);
        (a, b) = (l.topics[1], l.topics[2]);
        assertEq(a, appealId);
        assertEq(b, orderId);
        assertEq(l.data, abi.encode(uint8(2), jury.panelOf(appealId).drawBlock));
        vm.recordLogs();
        decide(appealId, all(0));
        l = _one(vm.getRecordedLogs(), INoxJury.VerdictFinal.selector);
        assertEq(l.topics[1], juryId);
        assertEq(l.data, abi.encode(uint256(0), true));
    }

    function test_aPanelThatFailsTwiceIsLogged() public {
        decide(juryId, [uint256(1), ABSENT, ABSENT, ABSENT, ABSENT]);
        vm.recordLogs();
        decide(juryId, [uint256(1), ABSENT, ABSENT, ABSENT, ABSENT]);
        Vm.Log memory l = _one(vm.getRecordedLogs(), INoxJury.JuryFailed.selector);
        assertEq(l.topics[1], juryId);
        assertEq(l.data.length, 0);
    }
}
