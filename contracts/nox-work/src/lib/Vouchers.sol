// SPDX-License-Identifier: AGPL-3.0-or-later
// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
pragma solidity 0.8.31;

/// @notice The pay-per-use Voucher the meter signs, unchanged from
/// nonos_nox_config::typed::VOUCHER, so the OS and the settlement hash it
/// identically.
library Vouchers {
    bytes32 internal constant TYPEHASH = keccak256(
        "Voucher(bytes32 channelId,address payer,address payee,bytes32 listingId,bytes32 unit,uint256 cumulative,uint64 seq,uint64 expiry,bytes32 usageRoot)"
    );

    struct Voucher {
        bytes32 channelId;
        address payer;
        address payee;
        bytes32 listingId;
        bytes32 unit;
        uint256 cumulative;
        uint64 seq;
        uint64 expiry;
        bytes32 usageRoot;
    }

    function structHash(Voucher calldata v) internal pure returns (bytes32) {
        return keccak256(
            abi.encode(
                TYPEHASH,
                v.channelId,
                v.payer,
                v.payee,
                v.listingId,
                v.unit,
                v.cumulative,
                v.seq,
                v.expiry,
                v.usageRoot
            )
        );
    }
}
