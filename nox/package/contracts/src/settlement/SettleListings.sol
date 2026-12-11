// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {SettleState} from "./SettleState.sol";
import {INoxMachineBondTypes} from "../interfaces/INoxMachineBondTypes.sol";
import {Ids} from "../lib/Ids.sol";
import {Statements} from "../lib/Statements.sol";

/// @notice Listings: what a bonded machine offers, signed as a LISTING
/// Statement and backed by stake locked from its bond for as long as the
/// listing or anything open against it lasts.
abstract contract SettleListings is SettleState {
    function list(Listing calldata l, Statements.Statement calldata s, bytes calldata sig)
        external
        whenNotPaused
        returns (bytes32 listingId)
    {
        listingId = Ids.listing(address(this), s.machineId, l.contentHash, l.salt);
        if (listings[listingId].machineId != bytes32(0)) revert ListingExists(listingId);
        if (l.priceModel > ESCROWED || l.kind == 0 || l.kind > 4) revert BadListing();
        if (l.payout == address(0)) revert ZeroAddress();
        uint256 minimum = bond.seatLock();
        if (l.stake < minimum) revert StakeTooSmall(l.stake, minimum);
        _checkStatement(s, sig, Statements.LISTING, listingId, keccak256(abi.encode(l)));
        bond.lock(s.machineId, l.stake);
        Entry storage e = listings[listingId];
        e.machineId = s.machineId;
        e.listing = l;
        e.active = true;
        e.stakeLocked = true;
        emit Listed(listingId, s.machineId, l.kind, l.priceModel, l.price, l.payout);
    }

    function delist(bytes32 listingId) external {
        Entry storage e = _entry(listingId);
        if (msg.sender != bond.operatorOf(e.machineId)) revert NotOperator();
        if (!e.active) revert WrongState();
        _close(listingId, e);
    }

    function listingOf(bytes32 listingId) external view returns (Entry memory) {
        return listings[listingId];
    }

    /// @dev The machine must be active and say it runs the release it is
    /// attested to now, under its newest attestation.
    function _checkStatement(
        Statements.Statement calldata s,
        bytes calldata sig,
        uint8 kind,
        bytes32 subject,
        bytes32 body
    ) internal view {
        if (s.kind != kind || s.subject != subject || s.body != body) {
            revert BadStatement();
        }
        if (!bond.isActive(s.machineId)) revert MachineInactive(s.machineId);
        INoxMachineBondTypes.Machine memory m = bond.machineOf(s.machineId);
        if (s.release != m.release || s.attestation + 1 != m.attestations) revert BadStatement();
        if (!bond.verifyStatement(s, sig)) revert BadStatement();
    }

    function _entry(bytes32 listingId) internal view returns (Entry storage e) {
        e = listings[listingId];
        if (e.machineId == bytes32(0)) revert UnknownListing(listingId);
    }

    function _usable(bytes32 listingId, uint8 priceModel) internal view returns (Entry storage e) {
        e = _entry(listingId);
        if (!e.active || !bond.isActive(e.machineId)) revert MachineInactive(e.machineId);
        if (e.listing.priceModel != priceModel) revert WrongPriceModel(e.listing.priceModel);
    }

    /// @dev Delists, and frees the stake once nothing open still rests on it.
    function _close(bytes32 listingId, Entry storage e) internal {
        if (e.active) {
            e.active = false;
            emit Delisted(listingId);
        }
        if (e.open == 0 && e.stakeLocked) {
            e.stakeLocked = false;
            bond.unlock(e.machineId, e.listing.stake);
        }
    }

    function _settleOpen(bytes32 listingId, Entry storage e) internal {
        --e.open;
        if (!e.active) _close(listingId, e);
    }
}
