# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The TPM quote parser and check (src/bond_tpm.vy). Fuzzed quotes, valid
and mutated, are read exactly as the QuoteParser of the reference reads them
(its forge-built QuoteHarness), or refused exactly where it refuses. A
quote signed by the attestation key passes; a changed quote, challenge,
release, key or signature is refused."""

import hashlib
import os
import struct

import boa
import pytest
from eth_abi import encode
from eth_hash.auto import keccak
from hypothesis import HealthCheck, given, settings, strategies as st

import p256
from conftest import load
from reference import _deploy_artifact

REF = os.path.join(os.path.dirname(__file__), "..", "..", "package", "contracts", "out",
                   "QuoteParser.t.sol", "QuoteHarness.json")
IMAGE_TAG = keccak(b"NONOS.nox.image.v1")


def quote(extra, banks=((0x000b, b"\x03\xff\xff\x00"),), digest=b"\x11" * 32,
          signer=b"\x00\x22" + b"\x0b" * 34, safe=1):
    q = struct.pack(">IH", 0xff544347, 0x8018)
    q += struct.pack(">H", len(signer)) + signer
    q += struct.pack(">H", 32) + extra
    q += b"\x00" * 16 + bytes([safe]) + b"\x00" * 8
    q += struct.pack(">I", len(banks))
    for alg, sel in banks:
        q += struct.pack(">HB", alg, len(sel)) + sel
    return q + struct.pack(">H", 32) + digest


def selection(q):
    signer = struct.unpack(">H", q[6:8])[0]
    start = 8 + signer + 34 + 25
    return q[start:len(q) - 34]


@pytest.fixture(scope="module")
def h():
    p256.install()
    return load("bond_tpm_harness.vy")


@pytest.fixture(scope="module")
def ref():
    if not os.path.exists(REF):
        pytest.skip("reference not built (nox/package/contracts, forge build)")
    return _deploy_artifact(REF, [], [], "QuoteHarness")


def test_a_signed_quote_passes_and_every_change_is_refused(h):
    key, x, y = p256.keypair(7)
    challenge = hashlib.sha256(b"challenge").digest()
    q = quote(challenge)
    sel = hashlib.sha256(selection(q)).digest()
    release = keccak(encode(["bytes32", "bytes32", "bytes32"], [IMAGE_TAG, sel, b"\x11" * 32]))
    assert h.image(sel, b"\x11" * 32) == release
    r, s = p256.sign(key, hashlib.sha256(q).digest())
    assert h.check(x, y, release, challenge, q, r, s)
    with boa.reverts("quote"):
        h.check(x, y, release, b"\x00" * 32, q, r, s)
    with boa.reverts("quote"):
        h.check(x, y, b"\x01" * 32, challenge, q, r, s)
    _, x2, y2 = p256.keypair(8)
    with boa.reverts("quote signature"):
        h.check(x2, y2, release, challenge, q, r, s)
    with boa.reverts("quote signature"):
        h.check(x, y, release, challenge, q, s, r)
    with boa.reverts("quote signature"):
        h.check(x, y, release, challenge, q, b"\x00" * 32, s)


def both(h, ref, q):
    try:
        want = ref.parse(q)
    except boa.BoaError:
        with boa.reverts("quote"):
            h.parse(q)
        return None
    assert list(h.parse(q)) == list(want)
    return want


def test_the_reference_cases_agree(h, ref):
    c = b"\x42" * 32
    for q in [quote(c), quote(c, banks=((0x0b, b"\xff\xff\xff"), (0x04, b"\x01\x00\x00"))),
              quote(c, banks=()), quote(c, banks=((0x0b, b"\x00" * 9),)), quote(c, safe=0),
              quote(c)[:-1], quote(c) + b"\x00", quote(c, signer=b"\x00" * 69)]:
        both(h, ref, q)
    q = quote(c)
    for n in range(len(q)):
        both(h, ref, q[:n])


@settings(max_examples=150, deadline=None, suppress_health_check=[HealthCheck.function_scoped_fixture])
@given(at=st.integers(0, 130), value=st.integers(0, 255), cut=st.integers(0, 3),
       banks=st.integers(1, 4), size=st.integers(0, 8))
def test_fuzzed_quotes_read_as_the_reference_reads_them(h, ref, at, value, cut, banks, size):
    q = bytearray(quote(b"\x5a" * 32, banks=tuple((0x0b, b"\xa5" * size) for _ in range(banks))))
    if at < len(q):
        q[at] = value
    both(h, ref, bytes(q[:len(q) - cut]))


def test_a_chain_without_the_precompile_refuses(h):
    """With nothing at 0x100 a call returns success and no data; the
    32-byte check refuses it, so no quote passes on such a chain."""
    from boa.vm.py_evm import register_raw_precompile

    def absent(computation):
        computation.output = b""
        return computation

    key, x, y = p256.keypair(7)
    challenge = hashlib.sha256(b"challenge").digest()
    q = quote(challenge)
    sel = hashlib.sha256(selection(q)).digest()
    release = keccak(encode(["bytes32", "bytes32", "bytes32"], [IMAGE_TAG, sel, b"\x11" * 32]))
    r, s = p256.sign(key, hashlib.sha256(q).digest())
    register_raw_precompile(p256.ADDRESS, absent, force=True)
    try:
        with boa.reverts("quote signature"):
            h.check(x, y, release, challenge, q, r, s)
    finally:
        p256.install()
    assert h.check(x, y, release, challenge, q, r, s)
