# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Reference model of the record of a shielded transfer and of the 66 public
words its proof is checked against (docs/security/private-transfers.md;
src/shield_record.vy, src/shield_statement.vy). NON-OS/STARKs' transfer AIR
takes exactly these words as its public input."""

from eth_hash.auto import keccak

WORDS = ("insert_index", "root_index", "new_root", "nf0", "nf1", "cm0", "cm1", "cm2",
         "fee", "tip", "asset", "amount_in", "amount_out", "counterparty")
SIZES = (4, 4, 32, 32, 32, 32, 32, 32, 8, 8, 20, 8, 8, 20)
HEADER = sum(SIZES)
PAYMENT = 1186  # the payment note sealed to its recipient with X-Wing
SEAL = 48  # the sender outgoing seal of the output values (shield_change.py)
NOTES = PAYMENT + SEAL
RECORD = HEADER + NOTES
VALUE_LIMIT = 2**61
INDEX_LIMIT = 2**30
UNIT = 10**9
P = 2**64 - 2**32 + 1
VALUES = ("fee", "tip", "amount_in", "amount_out")
INDICES = ("insert_index", "root_index")
ADDRESSES = ("asset", "counterparty")
PUB = 66


OFFSETS = {n: sum(SIZES[:i]) for i, n in enumerate(WORDS)}


def span(name):
    """The slice of a record that holds a field: span("cm0"), span("notes")."""
    if name == "notes":
        return slice(HEADER, RECORD)
    at = OFFSETS[name]
    return slice(at, at + SIZES[WORDS.index(name)])


class RecordError(ValueError):
    pass


def field_ok(w):
    x = int.from_bytes(w, "big")
    return all((x >> (64 * i)) & (2**64 - 1) < P for i in range(4))


def encode(rec):
    """A record as the pool reads it: the packed header, then the ciphertext."""
    if rec["amount_in"] and rec["amount_out"]:
        raise RecordError("both ways")
    out = b""
    for name, size in zip(WORDS, SIZES):
        v = rec[name]
        if name in VALUES + INDICES:
            limit = VALUE_LIMIT if name in VALUES else INDEX_LIMIT
            if not 0 <= v < limit:
                raise RecordError(f"{name} out of range")
            out += v.to_bytes(size, "big")
        elif name in ADDRESSES:
            if len(v) != 20:
                raise RecordError(f"{name} is not 20 bytes")
            out += v
        else:
            if len(v) != 32 or not field_ok(v):
                raise RecordError(f"{name} is not a field word")
            out += v
    if len(rec["notes"]) != NOTES:
        raise RecordError("ciphertext length")
    return out + rec["notes"]


def decode(raw):
    """The inverse of encode; refuses every byte string encode cannot produce."""
    if len(raw) != RECORD:
        raise RecordError("record length")
    rec = {}
    for name in WORDS:
        w = raw[span(name)]
        rec[name] = int.from_bytes(w, "big") if name in VALUES + INDICES else w
    rec["notes"] = raw[span("notes")]
    if encode(rec) != raw:
        raise RecordError("not canonical")
    return rec


def limbs(x, k, bits=64):
    return [(x >> (bits * i)) & (2**bits - 1) for i in range(k)]


def public_words(raw, chain_id, pool, payee, r_old, r_mem):
    """The 66 words, in order: chain id, pool, payee, R_old, R_mem, R', n,
    nf0, nf1, cm0, cm1, cm2, fee, tip, amount in, amount out, asset,
    counterparty, c = keccak256(ciphertext). Field words are four 64-bit
    limbs, low first, each already below p; addresses are five 32-bit limbs
    and c eight, low first, so every word is canonical and nothing is
    reduced."""
    rec = decode(raw)
    n = lambda b: int.from_bytes(b, "big")
    out = [chain_id] + limbs(n(pool), 5, 32) + limbs(n(payee), 5, 32) + limbs(n(r_old), 4) + limbs(n(r_mem), 4)
    out += limbs(n(rec["new_root"]), 4) + [rec["insert_index"]]
    for f in ("nf0", "nf1", "cm0", "cm1", "cm2"):
        out += limbs(n(rec[f]), 4)
    out += [rec["fee"], rec["tip"], rec["amount_in"], rec["amount_out"]]
    out += limbs(n(rec["asset"]), 5, 32) + limbs(n(rec["counterparty"]), 5, 32)
    out += limbs(n(keccak(rec["notes"])), 8, 32)
    assert len(out) == PUB and all(w < P for w in out)
    return out


def stand_in_proof(words):
    """What the test stand-in verifier accepts: keccak256 of the 66 words."""
    return keccak(b"".join(w.to_bytes(32, "big") for w in words))
