# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The shielded transfer record and batch digest: the pinned vectors that
NON-OS/STARKs' transfer AIR must reproduce, the Vyper module against the
reference model, its refusals, and the parser fuzzed."""

import json
import os

import boa
import pytest
from eth_hash.auto import keccak
from hypothesis import given, settings, strategies as st

import shield_record as sr
from conftest import HERE, load

VEC = os.path.join(HERE, "vectors", "shield_record.json")
POOL = bytes.fromhex("5e1d00000000000000000000000000000000c0de")


def det(label, n):
    """Deterministic bytes from a label, so the vectors regenerate exactly."""
    out, i = b"", 0
    while len(out) < n:
        out += keccak(label.encode() + i.to_bytes(4, "big"))
        i += 1
    return out[:n]


def record(tag, fee=0, tip=0, amount_in=0, amount_out=0, asset=bytes(20), to=bytes(20)):
    r = {k: det(f"{tag}/{k}", 32) for k in ("root", "nf0", "nf1", "cm0", "cm1", "cm2")}
    r.update(fee=fee, tip=tip, amount_in=amount_in, amount_out=amount_out, asset=asset, counterparty=to,
             notes=det(f"{tag}/notes", sr.NOTES))
    return sr.encode(r)


def cases():
    nox = bytes.fromhex("4e4f580000000000000000000000000000000001")
    agl = ((450_000 << 128) | 190_000).to_bytes(32, "big")
    fees = ((10**8 << 128) | 3 * 10**10).to_bytes(32, "big")
    bind = sr.gasbind(agl, 100_000, fees)
    edge = record("edge", sr.VALUE_LIMIT - 1, sr.VALUE_LIMIT - 1, 0, sr.VALUE_LIMIT - 1, b"\xff" * 20, b"\xff" * 20)
    return {
        "single-direct": (11155111, [record("a", fee=21_000)], bytes(32), bytes(20)),
        "three-4337": (11155111, [record(f"b{i}", fee=640_000, tip=1_000) for i in range(3)], bind, b"\x0a" * 20),
        "withdraw-token": (1, [record("c", fee=5, amount_out=7 * 10**9, asset=nox, to=b"\x0b" * 20)], bytes(32), b"\x0c" * 20),
        "deposit-eth": (1, [record("e", amount_in=3 * 10**9, to=b"\x0e" * 20)], bytes(32), b"\x0e" * 20),
        "edge-values": (1, [edge], bytes(32), b"\xff" * 20),
        "full-32": (11155111, [record(f"d{i}", fee=i, tip=i) for i in range(32)], bind, b"\x0d" * 20),
    }


def build():
    out = {"pool": POOL.hex(), "record_bytes": sr.RECORD, "unit": sr.UNIT, "value_limit": sr.VALUE_LIMIT}
    out["cases"] = {
        name: {
            "chain_id": cid,
            "gasbind": bind.hex(),
            "payee": payee.hex(),
            "records": [r.hex() for r in recs],
            "digests": [sr.digest(r).hex() for r in recs],
            "batch_digest": sr.batch_digest(recs, cid, POOL, bind, payee).hex(),
        }
        for name, (cid, recs, bind, payee) in cases().items()
    }
    return out


def test_vectors_are_pinned():
    with open(VEC) as f:
        assert json.load(f) == build()


def test_gasbind_matches_module():
    h = load("shield_record_harness.vy")
    agl, fees = os.urandom(32), os.urandom(32)
    assert h.gasbind(agl, 123_456, fees) == sr.gasbind(agl, 123_456, fees)


@pytest.mark.parametrize("name", list(cases()))
def test_module_matches_model(name):
    h = load("shield_record_harness.vy")
    cid, recs, bind, payee = cases()[name]
    saved = boa.env.evm.patch.chain_id
    boa.env.evm.patch.chain_id = cid
    try:
        pool = bytes.fromhex(h.address[2:])
        want = sr.batch_digest(recs, cid, pool, bind, payee)
        assert h.digest(b"".join(recs), bind, "0x" + payee.hex()) == want
    finally:
        boa.env.evm.patch.chain_id = saved


@pytest.mark.parametrize("offset", [192, 224, 288, 320])
def test_module_refuses_value_out_of_range(offset):
    h = load("shield_record_harness.vy")
    raw = bytearray(record("r"))
    raw[offset : offset + 32] = sr.VALUE_LIMIT.to_bytes(32, "big")
    with boa.reverts("value range"):
        h.digest(bytes(raw), bytes(32), "0x" + "00" * 20)


@pytest.mark.parametrize("offset", [256, 352])
def test_module_refuses_dirty_address_word(offset):
    h = load("shield_record_harness.vy")
    raw = bytearray(record("r"))
    raw[offset] = 1
    with boa.reverts("address word"):
        h.digest(bytes(raw), bytes(32), "0x" + "00" * 20)


@pytest.mark.parametrize("size", [0, 1, sr.RECORD - 1, sr.RECORD + 1, 2 * sr.RECORD - 32])
def test_module_refuses_partial_records(size):
    h = load("shield_record_harness.vy")
    with boa.reverts("record shape"):
        h.digest(det("p", size), bytes(32), "0x" + "00" * 20)


@settings(max_examples=300, deadline=None)
@given(st.binary(min_size=sr.RECORD, max_size=sr.RECORD))
def test_decode_accepts_only_what_encode_produces(raw):
    try:
        rec = sr.decode(raw)
    except sr.RecordError:
        return
    assert sr.encode(rec) == raw


@settings(max_examples=200, deadline=None)
@given(st.integers(0, sr.VALUE_LIMIT - 1), st.binary(min_size=20, max_size=20), st.binary(min_size=32, max_size=32))
def test_encode_decode_round_trip(v, a, w):
    rec = {k: w for k in ("root", "nf0", "nf1", "cm0", "cm1", "cm2")}
    rec.update(fee=v, tip=v, amount_in=0, amount_out=v, asset=a, counterparty=a, notes=bytes(sr.NOTES))
    assert sr.decode(sr.encode(rec)) == rec


def test_model_refuses_bad_shapes():
    rec = sr.decode(record("m"))
    for bad in ({"fee": sr.VALUE_LIMIT}, {"asset": bytes(19)}, {"root": bytes(31)}, {"notes": bytes(1)},
                {"amount_in": 1, "amount_out": 1}):
        with pytest.raises(sr.RecordError):
            sr.encode({**rec, **bad})
    with pytest.raises(sr.RecordError):
        sr.chain([])
    with pytest.raises(sr.RecordError):
        sr.chain([bytes(32)] * (sr.NMAX + 1))


def test_module_refuses_both_ways():
    h = load("shield_record_harness.vy")
    raw = bytearray(record("r", amount_in=1, amount_out=0))
    raw[320:352] = (1).to_bytes(32, "big")
    with boa.reverts("both ways"):
        h.digest(bytes(raw), bytes(32), "0x" + "00" * 20)
