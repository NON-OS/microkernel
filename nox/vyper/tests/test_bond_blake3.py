# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""BLAKE3 of one chunk (src/bond_blake3.vy) against BLAKE3 official test
vectors (every case of at most 1,024 bytes) and against the blake3 package,
the bindings of the Rust crate a NØNOS kernel hashes with: every block edge,
200 fuzzed inputs up to 1024 bytes, and the 94-byte qualifyingData
binding."""

import hashlib
import json
import os

import blake3
from hypothesis import HealthCheck, given, settings, strategies as st
import pytest

from bond_kit import POSTURE, bound
from conftest import load
from gas_fresh import cold


@pytest.fixture(scope="module")
def h():
    return load("bond_blake3_harness.vy")


VECTORS = os.path.join(os.path.dirname(__file__), "vectors", "blake3", "test_vectors.json")
PINNED = "dcb91ea8accc77e6d6e632af7cdc1a99a9f3ae78cf648da595c7d064db32f624"


def test_the_official_vectors_of_one_chunk(h):
    with open(VECTORS, "rb") as f:
        raw = f.read()
    assert hashlib.sha256(raw).hexdigest() == PINNED, "the vectors as BLAKE3 1.8.2 ships them"
    cases = [c for c in json.loads(raw)["cases"] if c["input_len"] <= 1024]
    assert [c["input_len"] for c in cases] == list(range(9)) + [63, 64, 65, 127, 128, 129,
                                                                1023, 1024]
    for c in cases:
        x = bytes(i % 251 for i in range(c["input_len"]))
        assert h.hash(x).hex() == c["hash"][:64], c["input_len"]


def test_every_block_edge(h):
    for n in (0, 1, 63, 64, 65, 127, 128, 129, 511, 512, 960, 1023, 1024):
        x = bytes((i * 7 + n) % 256 for i in range(n))
        assert h.hash(x) == blake3.blake3(x).digest(), n


def test_the_kernel_binding_and_its_gas(h):
    challenge = b"\x3c" * 32
    want = bound(challenge, POSTURE)
    root, rset, vendor, enforcing, grants, devices = POSTURE
    data = (b"nonos.attest.bind.v4" + challenge + root + rset + bytes([vendor, int(enforcing)])
            + grants.to_bytes(4, "big") + devices.to_bytes(4, "big"))
    with cold():
        assert len(data) == 126 and h.hash(data) == want
    print(f"BLAKE3 of the 126-byte binding: {h._computation.get_gas_used()} gas")


@settings(max_examples=200, deadline=None, suppress_health_check=[HealthCheck.function_scoped_fixture])
@given(x=st.binary(max_size=1024))
def test_fuzzed_inputs(h, x):
    assert h.hash(x) == blake3.blake3(x).digest()


def test_the_bond_folds_exactly_what_the_kernel_folds():
    """NoxQuoteCheck qualifyingData (nonos.attest.bind.v4) and the kit
    release-set rule equal the kernel, computed by binding.rs (through
    userland/nsh_attest) and release_set.rs (compiled unchanged), on the
    vectors in tests/vectors/binding.json: an empty set, one capsule, and a
    repeated capsule given out of order; and two postures."""
    import json
    import os
    from bond_kit import release_set
    hb = load("quote_bind_harness.vy")
    with open(os.path.join(os.path.dirname(__file__), "vectors", "binding.json")) as f:
        v = json.load(f)
    for c in v["release_sets"]:
        assert release_set([bytes.fromhex(m) for m in c["measurements"]]).hex() == c["release_set"]
    for c in v["bindings"]:
        posture = (bytes.fromhex(c["registry_root"]), bytes.fromhex(c["release_set"]), c["vendor"],
                   c["enforcing"], c["unconfined_grants"], c["identity_devices"])
        assert hb.bound(bytes.fromhex(c["challenge"]), posture).hex() == c["qualifying_data"]
        assert bound(bytes.fromhex(c["challenge"]), posture).hex() == c["qualifying_data"]
