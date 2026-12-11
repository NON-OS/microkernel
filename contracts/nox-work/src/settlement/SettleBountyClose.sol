// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {SettleDisputes} from "./SettleDisputes.sol";

/// @notice How a bounty ends without a winner, or before judging: refunds,
/// a lapse paid to the claimants, and the release of their claim locks.
abstract contract SettleBountyClose is SettleDisputes {
    uint8 internal constant BOUNTY_WON = 1;
    uint8 internal constant BOUNTY_UNMET = 2;
    uint8 internal constant BOUNTY_LAPSED = 3;
    uint8 internal constant BOUNTY_VOID = 4;

    /// @dev The poster never opened the vault: the pot goes to the
    /// claimants in equal parts, the remainder to the first.
    function lapseBounty(bytes32 bountyId) external nonReentrant {
        Bounty storage b = bounties[bountyId];
        if (b.state != BountyState.Open) revert WrongState();
        if (block.timestamp < b.revealEnd) revert TooEarly();
        if (b.claims == 0) return _closeBounty(bountyId, b, b.poster, BOUNTY_VOID, bytes32(0));
        uint256 pot = b.reward + b.juryFee;
        uint256 share = pot / b.claims;
        for (uint256 i; i < b.claims; ++i) {
            _refund(bond.ownerOf(b.claimants[i]), i == 0 ? pot - share * (b.claims - 1) : share);
        }
        _releaseClaims(b);
        b.state = BountyState.Closed;
        emit BountyClosed(bountyId, BOUNTY_LAPSED, bytes32(0));
    }

    function _closeBounty(
        bytes32 bountyId,
        Bounty storage b,
        address to,
        uint8 outcome,
        bytes32 winner
    ) internal {
        _refund(to, b.reward + b.juryFee);
        _releaseClaims(b);
        b.state = BountyState.Closed;
        emit BountyClosed(bountyId, outcome, winner);
    }

    function _releaseClaims(Bounty storage b) internal {
        for (uint256 i; i < b.claims; ++i) {
            bond.unlock(b.claimants[i], b.claimLock);
        }
    }
}
