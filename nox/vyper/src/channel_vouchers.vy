# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title channel_vouchers
@notice The pay-per-use voucher the meter signs (abi/NOX_WORK_V1.md), its
        EIP-712 struct hash, and its signer.
"""

import eip712_sig

VOUCHER_TYPEHASH: constant(bytes32) = keccak256(
    "Voucher(bytes32 channelId,address payer,address payee,bytes32 listingId,bytes32 unit,uint256 cumulative,uint64 seq,uint64 expiry,bytes32 usageRoot)"
)


struct Voucher:
    channelId: bytes32
    payer: address
    payee: address
    listingId: bytes32
    unit: bytes32
    cumulative: uint256
    seq: uint64
    expiry: uint64
    usageRoot: bytes32


@internal
@view
def signer(v: Voucher, sig: Bytes[65]) -> address:
    h: bytes32 = keccak256(abi_encode(VOUCHER_TYPEHASH, v.channelId, v.payer, v.payee, v.listingId,
        v.unit, v.cumulative, v.seq, v.expiry, v.usageRoot))
    return eip712_sig.recover(h, sig)
