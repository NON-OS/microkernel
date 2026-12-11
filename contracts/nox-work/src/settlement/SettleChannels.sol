// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;
import {ECDSA} from "@openzeppelin/contracts/utils/cryptography/ECDSA.sol";
import {EIP712} from "@openzeppelin/contracts/utils/cryptography/EIP712.sol";
import {SettleBounties} from "./SettleBounties.sol";
import {Ids} from "../lib/Ids.sol";
import {NoxFlow} from "../lib/NoxFlow.sol";
import {Vouchers} from "../lib/Vouchers.sol";

/// @notice Pay-per-use channels exactly as the meter already drives them:
/// a prefunded deposit, cumulative vouchers signed by the payer, settle by
/// anyone, close by anyone after expiry plus GRACE.
abstract contract SettleChannels is SettleBounties, EIP712 {
    function open(
        address payee,
        bytes32 listingId,
        uint256 amount,
        uint64 expiry,
        address reclaimTo
    ) external nonReentrant whenNotPaused returns (bytes32 channelId) {
        if (payee == address(0) || reclaimTo == address(0)) revert ZeroAddress();
        if (expiry <= block.timestamp + GRACE) revert BadExpiry(expiry);
        Entry storage e = listings[listingId];
        if (e.machineId != bytes32(0)) {
            _usable(listingId, PER_USE);
            if (payee != e.listing.payout) revert PayeeMismatch();
        }
        uint64 nonce = openNonce[msg.sender]++;
        channelId = Ids.channel(address(this), msg.sender, payee, listingId, nonce);
        channels[channelId] =
            Channel(msg.sender, payee, reclaimTo, expiry, nonce, false, listingId, amount, 0);
        _hold(amount);
        NoxFlow.pull(nox, msg.sender, amount);
        emit ChannelOpened(
            channelId, msg.sender, payee, listingId, amount, expiry, nonce, reclaimTo
        );
    }

    function topUp(bytes32 channelId, uint256 amount) external nonReentrant whenNotPaused {
        Channel storage c = _channel(channelId);
        if (c.closed || block.timestamp >= c.expiry) revert WrongState();
        c.deposited += amount;
        _hold(amount);
        NoxFlow.pull(nox, msg.sender, amount);
        emit ChannelToppedUp(channelId, c.deposited);
    }

    /// @dev A voucher at or below what is already settled is skipped, so a
    /// retried drain costs no revert; any other fault refuses the batch.
    function settle(Vouchers.Voucher[] calldata vs, bytes[] calldata sigs) external nonReentrant {
        if (vs.length != sigs.length) revert BadVoucher(vs.length);
        for (uint256 i; i < vs.length; ++i) {
            Vouchers.Voucher calldata v = vs[i];
            Channel storage c = channels[v.channelId];
            if (!_valid(c, v, sigs[i])) revert BadVoucher(i);
            if (v.cumulative <= c.settled) continue;
            uint256 paid = v.cumulative - c.settled;
            c.settled = v.cumulative;
            _settle(v.channelId, paid, c.payee, c.payee);
            emit ChannelSettled(v.channelId, v.cumulative, paid);
        }
    }

    function close(bytes32 channelId) external nonReentrant {
        Channel storage c = _channel(channelId);
        if (c.closed) revert WrongState();
        if (block.timestamp < uint256(c.expiry) + GRACE) revert TooEarly();
        c.closed = true;
        uint256 rest = c.deposited - c.settled;
        if (rest != 0) _refund(c.reclaimTo, rest);
        emit ChannelClosed(channelId, rest);
    }

    function deposited(bytes32 channelId) external view returns (uint256) {
        return channels[channelId].deposited;
    }

    function settled(bytes32 channelId) external view returns (uint256) {
        return channels[channelId].settled;
    }

    function expiryOf(bytes32 channelId) external view returns (uint64) {
        return channels[channelId].expiry;
    }

    function closed(bytes32 channelId) external view returns (bool) {
        return channels[channelId].closed;
    }

    function channelOf(bytes32 channelId) external view returns (Channel memory) {
        return channels[channelId];
    }

    function _valid(Channel storage c, Vouchers.Voucher calldata v, bytes calldata sig)
        private
        view
        returns (bool)
    {
        if (c.payer == address(0) || c.closed) return false;
        if (block.timestamp >= uint256(c.expiry) + GRACE) return false;
        if (v.payer != c.payer || v.payee != c.payee || v.listingId != c.listingId) return false;
        if (v.expiry != c.expiry || v.cumulative > c.deposited) return false;
        Entry storage e = listings[c.listingId];
        if (e.machineId != bytes32(0) && v.unit != e.listing.unit) return false;
        bytes32 digest = _hashTypedDataV4(Vouchers.structHash(v));
        (address signer, ECDSA.RecoverError err,) = ECDSA.tryRecoverCalldata(digest, sig);
        return err == ECDSA.RecoverError.NoError && signer == c.payer;
    }

    function _channel(bytes32 channelId) private view returns (Channel storage c) {
        c = channels[channelId];
        if (c.payer == address(0)) revert UnknownChannel(channelId);
    }
}
