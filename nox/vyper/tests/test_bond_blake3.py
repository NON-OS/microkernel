# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""BLAKE3 of one chunk (src/bond_blake3.vy) against the blake3 package, the
bindings of the Rust crate a NØNOS kernel hashes with: every block edge, 200
fuzzed inputs up to 1024 bytes, and the 94-byte qualifyingData binding."""

import blake3
from hypothesis import HealthCheck, given, settings, strategies as st
import pytest

from bond_kit import POSTURE, bound
from conftest import load


@pytest.fixture(scope="module")
def h():
    return load("bond_blake3_harness.vy")


def test_every_block_edge(h):
    for n in (0, 1, 63, 64, 65, 127, 128, 129, 511, 512, 960, 1023, 1024):
        x = bytes((i * 7 + n) % 256 for i in range(n))
        assert h.hash(x) == blake3.blake3(x).digest(), n


def test_the_kernel_binding_and_its_gas(h):
    challenge = b"\x3c" * 32
    want = bound(challenge, POSTURE)
    root, vendor, enforcing, grants, devices = POSTURE
    data = (b"nonos.attest.bind.v3" + challenge + root + bytes([vendor, int(enforcing)])
            + grants.to_bytes(4, "big") + devices.to_bytes(4, "big"))
    assert len(data) == 94 and h.hash(data) == want
    print(f"BLAKE3 of the 94-byte binding: {h._computation.get_gas_used()} gas")


@settings(max_examples=200, deadline=None, suppress_health_check=[HealthCheck.function_scoped_fixture])
@given(x=st.binary(max_size=1024))
def test_fuzzed_inputs(h, x):
    assert h.hash(x) == blake3.blake3(x).digest()


def test_the_bond_folds_exactly_what_the_kernel_folds():
    """The qualifyingData of NoxQuoteCheck equals the kernel, computed by
    binding.rs compiled through userland/nsh_attest, on three postures
    covering both enforcing values, zero and maximal counts and a count
    whose four bytes all differ (tests/vectors/binding.json)."""
    import json
    import os
    hb = load("quote_bind_harness.vy")
    with open(os.path.join(os.path.dirname(__file__), "vectors", "binding.json")) as f:
        cases = json.load(f)["cases"]
    for c in cases:
        posture = (bytes.fromhex(c["registry_root"]), c["vendor"], c["enforcing"],
                   c["unconfined_grants"], c["identity_devices"])
        assert hb.bound(bytes.fromhex(c["challenge"]), posture).hex() == c["qualifying_data"]
        assert bound(bytes.fromhex(c["challenge"]), posture).hex() == c["qualifying_data"]
