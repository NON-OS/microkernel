# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Reference model of the shielded transfer record and the batch digest
(docs/security/private-transfers.md; src/shield_record.vy). The transfer
AIR in NON-OS/STARKs computes `digest` over these exact bytes, and the final
the only public input of proof is `batch_digest`."""

from eth_hash.auto import keccak

WORDS = ("root", "nf0", "nf1", "cm0", "cm1", "cm2", "fee", "tip", "asset", "amount_in", "amount_out", "counterparty")
NOTES = 1378
RECORD = 32 * len(WORDS) + NOTES
NMAX = 32
VALUE_LIMIT = 2**62
UNIT = 10**9
VALUES = ("fee", "tip", "amount_in", "amount_out")
ADDRESSES = ("asset", "counterparty")


class RecordError(ValueError):
    pass


def encode(rec):
    """A record as the pool reads it: 12 big-endian words, then the ciphertext."""
    if rec["amount_in"] and rec["amount_out"]:
        raise RecordError("both ways")
    out = b""
    for name in WORDS:
        v = rec[name]
        if name in VALUES:
            if not 0 <= v < VALUE_LIMIT:
                raise RecordError(f"{name} out of range")
            out += v.to_bytes(32, "big")
        elif name in ADDRESSES:
            if len(v) != 20:
                raise RecordError(f"{name} is not 20 bytes")
            out += bytes(12) + v
        else:
            if len(v) != 32:
                raise RecordError(f"{name} is not 32 bytes")
            out += v
    if len(rec["notes"]) != NOTES:
        raise RecordError("ciphertext length")
    return out + rec["notes"]


def decode(raw):
    """The inverse of encode; refuses every byte string encode cannot produce."""
    if len(raw) != RECORD:
        raise RecordError("record length")
    rec = {}
    for i, name in enumerate(WORDS):
        w = raw[32 * i : 32 * i + 32]
        if name in VALUES:
            v = int.from_bytes(w, "big")
            if v >= VALUE_LIMIT:
                raise RecordError(f"{name} out of range")
            rec[name] = v
        elif name in ADDRESSES:
            if any(w[:12]):
                raise RecordError(f"{name} word")
            rec[name] = w[12:]
        else:
            rec[name] = w
    rec["notes"] = raw[32 * len(WORDS) :]
    if rec["amount_in"] and rec["amount_out"]:
        raise RecordError("both ways")
    return rec


def digest(raw):
    """d = keccak256(record)."""
    if len(raw) != RECORD:
        raise RecordError("record length")
    return keccak(raw)


def chain(digests):
    """h_0 = 0, h_i = keccak256(h_{i-1} || d_i)."""
    if not 0 < len(digests) <= NMAX:
        raise RecordError("batch size")
    h = bytes(32)
    for d in digests:
        h = keccak(h + d)
    return h


def batch_digest(records, chain_id, pool, gasbind, payee):
    """D = keccak256(abi.encode(uint256 chain_id, address pool, bytes32 h, bytes32 gasbind, address payee))."""
    h = chain([digest(r) for r in records])
    return keccak(chain_id.to_bytes(32, "big") + bytes(12) + pool + h + gasbind + bytes(12) + payee)


def gasbind(account_gas_limits, pre_verification_gas, gas_fees):
    """keccak256(abi.encode(bytes32, uint256, bytes32)) of the ERC-4337 gas words."""
    return keccak(account_gas_limits + pre_verification_gas.to_bytes(32, "big") + gas_fees)
