// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {IVerdictSink} from "../interfaces/INoxJury.sol";
import {EvenSplit} from "../lib/EvenSplit.sol";
import {Ids} from "../lib/Ids.sol";
import {NoxFlow} from "../lib/NoxFlow.sol";
import {JurySeats} from "./JurySeats.sol";

/// @notice A verdict waits APPEAL_WINDOW before the contract that opened
/// the panel hears it. Within the window anyone may deposit five seat locks
/// to have five fresh jurors judge the subject again; their verdict is final.
/// The first panel's seats stay locked until then and are charged against
/// the final verdict. A reversal refunds the deposit; an upheld verdict pays
/// it to the second majority.
abstract contract JuryAppeal is JurySeats {
    function appeal(bytes32 juryId) external returns (bytes32 appealId) {
        Decision storage d = decisions[juryId];
        if (d.state != DecisionState.Appealable) revert WrongState();
        if (block.timestamp >= d.appealEnd) revert TooLate();
        Panel storage p = panels[juryId];
        uint256 deposit = APPEAL_SEATS * bond.seatLock();
        appealId = Ids.jury(address(this), p.subjectKind, p.subjectId, ROUND_APPEAL);
        (d.state, d.appellant, d.deposit, d.appealId) =
        (DecisionState.Appealed, msg.sender, deposit, appealId);
        held += deposit;
        appealOf[appealId] = juryId;
        Panel storage a = panels[appealId];
        (a.subjectKind, a.subjectId, a.round) = (p.subjectKind, p.subjectId, ROUND_APPEAL);
        a.state = PanelState.Open;
        a.drawBlock = _drawBlock();
        a.exclude = p.exclude;
        for (uint256 i; i < SIZE; ++i) {
            a.exclude.push(p.jurors[i]);
        }
        _enqueue(appealId);
        NoxFlow.pull(nox, msg.sender, deposit);
        emit Appealed(juryId, appealId, msg.sender, deposit);
        emit JuryOpened(appealId, a.subjectKind, a.subjectId, a.drawBlock);
    }

    /// @dev Anyone, once the window has passed with no appeal.
    function finalize(bytes32 juryId) external {
        Decision storage d = decisions[juryId];
        if (d.state != DecisionState.Appealable) revert WrongState();
        if (block.timestamp < d.appealEnd) revert TooEarly();
        d.state = DecisionState.Final;
        _settleSeats(juryId, panels[juryId], true, d.outcome);
        emit VerdictFinal(juryId, d.outcome, false);
        IVerdictSink(clientOf[juryId]).onVerdict(juryId, d.outcome, false, d.winners);
    }

    /// @dev An appeal panel's verdict is final at once; a first panel's
    /// waits, its seats still locked.
    function _decide(bytes32 juryId, uint256 outcome, address[] memory winners) internal {
        bytes32 origin = appealOf[juryId];
        if (origin != bytes32(0)) {
            _settleSeats(juryId, panels[juryId], true, outcome);
            return _closeAppeal(origin, outcome, false, winners);
        }
        Decision storage d = decisions[juryId];
        (d.outcome, d.winners, d.state) = (outcome, winners, DecisionState.Appealable);
        d.appealEnd = uint64(block.timestamp) + APPEAL_WINDOW;
        emit Decided(juryId, outcome, d.appealEnd);
    }

    /// @dev A failed panel is reported at once; a failed appeal leaves the
    /// first verdict standing.
    function _report(bytes32 juryId, bool failed) internal {
        bytes32 origin = appealOf[juryId];
        if (origin != bytes32(0)) return _closeAppeal(origin, 0, failed, new address[](0));
        IVerdictSink(clientOf[juryId]).onVerdict(juryId, 0, failed, new address[](0));
    }

    function _closeAppeal(bytes32 juryId, uint256 outcome, bool failed, address[] memory winners)
        private
    {
        Decision storage d = decisions[juryId];
        d.state = DecisionState.Final;
        held -= d.deposit;
        bool reversed = !failed && outcome != d.outcome;
        if (failed || reversed || winners.length == 0) {
            _credit(d.appellant, d.deposit);
        } else {
            (uint256 share, uint256 rest) = EvenSplit.split(d.deposit, winners.length);
            for (uint256 i; i < winners.length; ++i) {
                _credit(winners[i], share);
            }
            _credit(winners[0], rest);
        }
        if (reversed) (d.outcome, d.winners) = (outcome, winners);
        _settleSeats(juryId, panels[juryId], true, d.outcome);
        emit VerdictFinal(juryId, d.outcome, reversed);
        IVerdictSink(clientOf[juryId]).onVerdict(juryId, d.outcome, false, d.winners);
    }

    function withdrawCredit(address to) external {
        uint256 amount = credit[msg.sender];
        if (amount == 0) revert NothingToWithdraw();
        credit[msg.sender] = 0;
        totalCredit -= amount;
        NoxFlow.send(nox, to, amount);
    }

    function _credit(address to, uint256 amount) private {
        credit[to] += amount;
        totalCredit += amount;
    }
}
