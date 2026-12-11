# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The shielded transfer record and its 66 public words: the pinned vectors
NON-OS/STARKs' transfer AIR must reproduce, the Vyper modules against the
reference model, their refusals, and the parser fuzzed."""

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
    out, i = b"", 0
    while len(out) < n:
        out += keccak(label.encode() + i.to_bytes(4, "big"))
        i += 1
    return out[:n]


def fword(label):
    """A deterministic canonical Goldilocks word."""
    return b"".join((int.from_bytes(det(f"{label}/{i}", 8), "big") % sr.P).to_bytes(8, "big") for i in range(4))


def record(tag, n=0, i=0, **kw):
    r = {k: fword(f"{tag}/{k}") for k in ("new_root", "nf0", "nf1", "cm0", "cm1", "cm2")}
    r.update(insert_index=n, root_index=i, fee=0, tip=0, amount_in=0, amount_out=0, asset=bytes(20),
             counterparty=bytes(20), notes=det(f"{tag}/notes", sr.NOTES))
    r.update(kw)
    return sr.encode(r)


def cases():
    nox = bytes.fromhex("4e4f580000000000000000000000000000000001")
    top = sr.P - 1
    edge = {k: (top * (2**192 + 2**128 + 2**64 + 1)).to_bytes(32, "big") for k in ("nf0", "cm2")}
    return {
        "transfer": (11155111, record("a", n=5, i=3, fee=21_000, tip=7), b"\x0a" * 20, fword("r_old"), fword("r_mem")),
        "deposit-eth": (1, record("b", amount_in=3 * 10**9, counterparty=b"\x0b" * 20), b"\x0b" * 20, fword("e"), fword("e")),
        "withdraw-token": (1, record("c", n=2**30 - 1, i=2**30 - 8192, amount_out=7 * 10**9, asset=nox,
                                     counterparty=b"\x0c" * 20), b"\x0d" * 20, fword("o"), fword("m")),
        "edge-values": (1, record("d", fee=sr.VALUE_LIMIT - 1, tip=sr.VALUE_LIMIT - 1, amount_out=sr.VALUE_LIMIT - 1,
                                  asset=b"\xff" * 20, counterparty=b"\xff" * 20, **edge), b"\xff" * 20, fword("x"), fword("y")),
    }


def build():
    out = {"pool": POOL.hex(), "record_bytes": sr.RECORD, "public_words": sr.PUB, "unit": sr.UNIT,
           "value_limit": sr.VALUE_LIMIT, "cases": {}}
    for name, (cid, raw, payee, r_old, r_mem) in cases().items():
        out["cases"][name] = {"chain_id": cid, "payee": payee.hex(), "r_old": r_old.hex(), "r_mem": r_mem.hex(),
                              "record": raw.hex(),
                              "public_words": [str(w) for w in sr.public_words(raw, cid, POOL, payee, r_old, r_mem)]}
    return out


def test_vectors_are_pinned():
    with open(VEC) as f:
        assert json.load(f) == build()


@pytest.mark.parametrize("name", list(cases()))
def test_module_matches_model(name):
    h = load("shield_record_harness.vy")
    cid, raw, payee, r_old, r_mem = cases()[name]
    saved = boa.env.evm.patch.chain_id
    boa.env.evm.patch.chain_id = cid
    try:
        got = h.words(raw, "0x" + payee.hex(), r_old, r_mem)
        want = sr.public_words(raw, cid, bytes.fromhex(h.address[2:]), payee, r_old, r_mem)
        assert list(got) == want
    finally:
        boa.env.evm.patch.chain_id = saved


def _refused(raw, reason):
    h = load("shield_record_harness.vy")
    with boa.reverts(reason):
        h.words(bytes(raw), "0x" + "00" * 20, bytes(32), bytes(32))


def _put(raw, name, value):
    at = sr.span(name)
    raw[at] = value.to_bytes(at.stop - at.start, "big")


@pytest.mark.parametrize("name", sr.VALUES)
def test_values_at_the_limit_are_refused(name):
    raw = bytearray(record("v"))
    _put(raw, name, sr.VALUE_LIMIT)
    _refused(raw, "value range")


@pytest.mark.parametrize("name", sr.INDICES)
def test_indices_past_the_tree_are_refused(name):
    raw = bytearray(record("i"))
    _put(raw, name, 2**30)
    _refused(raw, "index range")


@pytest.mark.parametrize("name,limb", [(n, l) for n in ("new_root", "nf0", "nf1", "cm0", "cm1", "cm2") for l in range(4)])
def test_non_canonical_limbs_are_refused(name, limb):
    raw = bytearray(record("f"))
    at = sr.span(name).start + 24 - 8 * limb
    raw[at : at + 8] = sr.P.to_bytes(8, "big")
    _refused(raw, "field word")


def test_the_header_has_no_padding():
    """Every header byte belongs to a field, so no byte can be changed
    without changing a public word."""
    assert sr.HEADER == 272 and sr.RECORD == 1506
    covered = sorted(i for n in sr.WORDS for i in range(sr.span(n).start, sr.span(n).stop))
    assert covered == list(range(sr.HEADER))


def test_both_ways_is_refused():
    raw = bytearray(record("w", amount_in=1))
    _put(raw, "amount_out", 1)
    _refused(raw, "both ways")


@settings(max_examples=300, deadline=None)
@given(st.binary(min_size=sr.RECORD, max_size=sr.RECORD))
def test_decode_accepts_only_what_encode_produces(raw):
    try:
        rec = sr.decode(raw)
    except sr.RecordError:
        return
    assert sr.encode(rec) == raw


def test_every_public_word_is_canonical():
    for cid, raw, payee, r_old, r_mem in cases().values():
        assert all(w < sr.P for w in sr.public_words(raw, cid, POOL, payee, r_old, r_mem))
