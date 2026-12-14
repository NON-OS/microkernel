# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""eip712_sig.recover at the bounds of s and v: s up to half the order of
secp256k1 is taken and one above it refused, v only 27 or 28, a
signature only 65 bytes. Each refusal returns the zero address although
ecrecover would give a signer, so the bound, not the curve, refuses it."""

import boa
from eth_keys import keys
from eth_utils import keccak

from conftest import load

N = 0xFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141
HALF_N = N // 2
R = 0x79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798
STRUCT = keccak(b"a struct hash")
ZERO = "0x0000000000000000000000000000000000000000"


def _signer(h, r, s, v):
    """The address ecrecover gives for the digest of `h`, as the curve sees it."""
    digest = keccak(b"\x19\x01" + h.domain_separator() + STRUCT)
    sig = keys.Signature(vrs=(v - 27, r, s))
    return sig.recover_public_key_from_msg_hash(digest).to_checksum_address()


def _sig(r, s, v):
    return r.to_bytes(32, "big") + s.to_bytes(32, "big") + bytes([v])


def test_s_at_half_the_order_is_taken():
    h = load("eip712_harness.vy")
    for v in (27, 28):
        assert h.recover(STRUCT, _sig(R, HALF_N, v)) == _signer(h, R, HALF_N, v) != ZERO


def test_s_one_over_half_the_order_is_refused():
    h = load("eip712_harness.vy")
    for v in (27, 28):
        assert _signer(h, R, HALF_N + 1, v) != ZERO
        assert h.recover(STRUCT, _sig(R, HALF_N + 1, v)) == ZERO


def test_v_other_than_27_or_28_and_other_lengths_are_refused():
    h = load("eip712_harness.vy")
    for v in (0, 1, 26, 29):
        assert h.recover(STRUCT, _sig(R, 1, v)) == ZERO
    good = _sig(R, 1, 27)
    assert h.recover(STRUCT, good) != ZERO
    assert h.recover(STRUCT, good[:64]) == ZERO


def test_the_domain_moves_with_the_chain():
    h = load("eip712_harness.vy")
    before = h.domain_separator()
    chain = boa.env.evm.patch.chain_id
    try:
        boa.env.evm.patch.chain_id = chain + 1
        assert h.domain_separator() != before
    finally:
        boa.env.evm.patch.chain_id = chain
