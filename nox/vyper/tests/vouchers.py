# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Signs pay-per-use vouchers the way the meter does: EIP-712 typed data
under the domain "NONOS Settlement", version "1"."""

import boa
from eth_account import Account
from eth_account.messages import encode_typed_data

VOUCHER = [
    {"name": "channelId", "type": "bytes32"}, {"name": "payer", "type": "address"},
    {"name": "payee", "type": "address"}, {"name": "listingId", "type": "bytes32"},
    {"name": "unit", "type": "bytes32"}, {"name": "cumulative", "type": "uint256"},
    {"name": "seq", "type": "uint64"}, {"name": "expiry", "type": "uint64"},
    {"name": "usageRoot", "type": "bytes32"},
]
DOMAIN = [
    {"name": "name", "type": "string"}, {"name": "version", "type": "string"},
    {"name": "chainId", "type": "uint256"}, {"name": "verifyingContract", "type": "address"},
]
N = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141


def voucher(cid, payer, payee, lid, cumulative, expiry, seq=0, unit=b"\x00" * 32):
    return (cid, payer, payee, lid, unit, cumulative, seq, expiry, b"\x00" * 32)


def sign(key, contract, v):
    names = [f["name"] for f in VOUCHER]
    msg = {
        "types": {"EIP712Domain": DOMAIN, "Voucher": VOUCHER},
        "primaryType": "Voucher",
        "domain": {"name": "NONOS Settlement", "version": "1",
                   "chainId": boa.env.evm.patch.chain_id, "verifyingContract": contract},
        "message": dict(zip(names, v)),
    }
    s = Account.sign_message(encode_typed_data(full_message=msg), key)
    return s.signature


def high_s(sig):
    """The same signature in its other, high-s form."""
    r, s, v = sig[:32], int.from_bytes(sig[32:64], "big"), sig[64]
    return r + (N - s).to_bytes(32, "big") + bytes([55 - v])
