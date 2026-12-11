# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The shared-path walk (src/v4_merkle.vy) and the tree openings
(src/v4_trees.vy) on the three attestation proofs, at the positions v4
verifier draws for them (tests/vectors/v4/positions.json), and the bare walk
against a Python mirror of `merkle::multi::expand` (tests/v4_merkle.py)."""

import json
import os
import random

import boa
import pytest
from hypothesis import HealthCheck, given, settings, strategies as st

from conftest import load
from gas_fresh import cold
from test_v4_header import VEC, vector
from v4_merkle import root, stream_len
from v4_wire import decode

KINDS = ["kernel", "capsule", "bootloader"]
with open(os.path.join(VEC, "positions.json")) as f:
    POS = json.load(f)["positions"]


@pytest.fixture(scope="module")
def h():
    return load("v4_trees_harness.vy")


@pytest.mark.parametrize("kind", KINDS)
def test_every_opened_value_is_under_its_root(h, kind):
    proof, words = vector(kind)
    assert h.open_attest(proof, words, POS[kind])


def test_gas_of_the_openings(h):
    proof, words = vector("kernel")
    with cold():
        h.decode_attest(proof, words, POS["kernel"])
    base = h._computation.get_gas_used()
    with cold():
        h.open_attest(proof, words, POS["kernel"])
    full = h._computation.get_gas_used()
    print(f"openings of a {len(proof)}-byte proof: {full - base} gas over decoding "
          f"({full} with header and decode), calldata excluded")


@pytest.mark.parametrize("kind", KINDS)
def test_another_position_is_refused(h, kind):
    proof, words = vector(kind)
    for k in (0, 13, 25):
        pos = list(POS[kind])
        pos[k] ^= 1 << (k % 20)
        with boa.reverts("merkle"):
            h.open_attest(proof, words, pos)


def test_a_position_too_many_or_too_few_is_refused(h):
    proof, words = vector("kernel")
    with boa.reverts("shape"):
        h.open_attest(proof, words, POS["kernel"][:-1])
    with boa.reverts("shape"):
        h.open_attest(proof, words, POS["kernel"] + [7])


def sections(proof):
    L = decode(proof, 33, 8, True)
    nq, w = L["n_q"], L["queries"][1]
    return [
        L["fri_queries"][0] + 5,                       # a fold group value
        L["queries"][0] + 3 * (8 * w + 16) + 1,        # a region column
        L["queries"][0] + 8 * L["region_width"] + 2,   # a permutation column
        L["queries"][0] + 8 * w + 9,                   # a composition value
        L["openings"] + 3,                             # a periodic opening
    ] + [a + 4 + 32 * (n // 2) for a, n in L["streams"]]  # a digest of each stream


@pytest.mark.parametrize("kind", KINDS)
def test_a_changed_opening_or_sibling_is_refused(h, kind):
    proof, words = vector(kind)
    for at in sections(proof):
        bad = bytearray(proof)
        bad[at] ^= 1
        bad = bytes(bad)
        assert decode(bad, 33, 8, True) is not None
        with boa.reverts("merkle"):
            h.open_attest(bad, words, POS[kind])


def walk(h, depth, idx, leaves, stream):
    want = root(depth, list(zip(idx, leaves)), stream)
    if want is None:
        with boa.reverts("merkle"):
            h.root(b"".join(stream), depth, idx, leaves)
    else:
        assert h.root(b"".join(stream), depth, idx, leaves) == want


@settings(max_examples=150, deadline=None, suppress_health_check=[HealthCheck.function_scoped_fixture])
@given(depth=st.integers(1, 14), n=st.integers(1, 32), delta=st.sampled_from([0, 0, 0, -1, 1]),
       seed=st.integers(0, 2**32))
def test_the_walk_matches_expand(h, depth, n, delta, seed):
    rnd = random.Random(seed)
    idx = [rnd.randrange(1 << depth) for _ in range(n)]
    if rnd.random() < 0.3:
        idx[-1] = idx[0]  # a repeated index
    digest = {i: rnd.randbytes(32) for i in idx}
    leaves = [digest[i] for i in idx]
    if rnd.random() < 0.1 and n > 1 and idx[0] == idx[-1]:
        leaves[-1] = rnd.randbytes(32)  # two leaves at one index that differ
    if rnd.random() < 0.1:
        idx[0] = (1 << depth) + rnd.randrange(4)  # outside the tree
    count = max(0, stream_len(depth, [i % (1 << depth) for i in idx]) + delta)
    walk(h, depth, idx, leaves, [rnd.randbytes(32) for _ in range(count)])
