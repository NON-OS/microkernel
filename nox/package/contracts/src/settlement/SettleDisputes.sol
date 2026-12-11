// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {SettleOrders} from "./SettleOrders.sol";
import {NoxFlow} from "../lib/NoxFlow.sol";

/// @notice Contested deliveries and challenged scores. Whoever opens a
/// dispute pays the jury fee and the jurors who voted with the outcome are
/// paid from it; the side the jury rules against loses its stake or bond.
abstract contract SettleDisputes is SettleOrders {
    /// @dev Bit 0 of an order or score verdict: the claim of the machine holds.
    uint256 internal constant HOLDS = 1;
    uint256 internal constant MAX_CHALLENGES = 2 ** 32;

    function contest(bytes32 orderId) external nonReentrant whenNotPaused {
        Order storage o = orders[orderId];
        if (msg.sender != o.buyer) revert NotBuyer();
        if (o.state != OrderState.Held) revert WrongState();
        if (block.timestamp >= o.heldUntil) revert TooLate();
        o.state = OrderState.Contested;
        bytes32 machineId = listings[o.listingId].machineId;
        _openDispute(SUBJECT_ORDER, orderId, machineId, 0, orderId);
    }

    function challengeScore(bytes32 listingId) external nonReentrant whenNotPaused {
        require(bond.juryReady(), "too few machines");
        Entry storage e = _entry(listingId);
        if (!e.active || e.listing.claimHash == bytes32(0)) revert WrongState();
        if (scoreOpen[listingId]) revert ChallengeOpen();
        uint256 n = scoreChallenges[listingId];
        if (n >= MAX_CHALLENGES) revert TooManyChallenges();
        scoreChallenges[listingId] = n + 1;
        scoreOpen[listingId] = true;
        ++e.open;
        bytes32 juryId = _openDispute(
            SUBJECT_SCORE,
            listingId,
            e.machineId,
            e.listing.stake,
            keccak256(abi.encode(listingId, n))
        );
        emit ScoreChallenged(listingId, msg.sender, juryId);
    }

    function onVerdict(bytes32 juryId, uint256 outcome, bool failed, address[] calldata winners)
        external
        nonReentrant
    {
        if (msg.sender != address(jury)) revert NotJury();
        Dispute storage d = disputes[juryId];
        if (d.kind == SUBJECT_BOUNTY) return _bountyVerdict(juryId, d, outcome, failed, winners);
        if (failed) {
            _refund(d.disputer, d.fee + d.deposit);
        } else {
            _payJurors(d.fee, winners);
        }
        if (d.kind == SUBJECT_ORDER) {
            _orderVerdict(d, failed, outcome & HOLDS != 0);
        } else {
            _scoreVerdict(d, failed, outcome & HOLDS != 0);
        }
        delete disputes[juryId];
    }

    function _openDispute(
        uint8 kind,
        bytes32 subjectId,
        bytes32 machineId,
        uint256 deposit,
        bytes32 jurySubject
    ) internal returns (bytes32 juryId) {
        uint256 fee = juryFee;
        bytes32[] memory exclude = new bytes32[](1);
        exclude[0] = machineId;
        juryId = jury.open(kind, jurySubject, exclude);
        disputes[juryId] = Dispute(kind, subjectId, msg.sender, fee, deposit);
        uint256 total = fee + deposit;
        if (total != 0) {
            _hold(total);
            NoxFlow.pull(nox, msg.sender, total);
        }
    }

    function _orderVerdict(Dispute storage d, bool failed, bool holds) private {
        Order storage o = orders[d.subjectId];
        if (failed || !holds) {
            if (!failed) _slash(listings[o.listingId].machineId, o.buyer);
            _refundOrder(d.subjectId, o);
        } else {
            _payOrder(d.subjectId, o);
        }
    }

    function _scoreVerdict(Dispute storage d, bool failed, bool holds) private {
        Entry storage e = listings[d.subjectId];
        scoreOpen[d.subjectId] = false;
        if (failed) {
            _settleOpen(d.subjectId, e);
        } else if (holds) {
            if (d.deposit != 0) _refund(e.listing.payout, d.deposit);
            _settleOpen(d.subjectId, e);
        } else {
            if (d.deposit != 0) _refund(d.disputer, d.deposit);
            _slash(e.machineId, d.disputer);
            --e.open;
            e.stakeLocked = false;
            if (e.active) {
                e.active = false;
                emit Delisted(d.subjectId);
            }
        }
    }

    /// @dev A machine already slashed for something else has nothing left;
    /// the verdict still stands for the order or listing.
    function _slash(bytes32 machineId, address prover) internal {
        if (bond.machineOf(machineId).bond != 0) bond.slashFor(machineId, prover);
    }

    function _bountyVerdict(
        bytes32 juryId,
        Dispute storage d,
        uint256 outcome,
        bool failed,
        address[] calldata winners
    ) internal virtual;
}
