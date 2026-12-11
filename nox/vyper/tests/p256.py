# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""P256VERIFY (EIP-7951) at address 0x100 for the test EVM, which does not
carry it: 160 bytes in (hash, r, s, x, y), one word equal to 1 out for a
valid signature, empty output for anything else. Verification is the
those of `cryptography` package, over the prehashed digest."""

from boa.vm.py_evm import register_raw_precompile
from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives import hashes
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.asymmetric.utils import (
    Prehashed, decode_dss_signature, encode_dss_signature)

N = 0xFFFFFFFF00000000FFFFFFFFFFFFFFFFBCE6FAADA7179E84F3B9CAC2FC632551
ADDRESS = b"\x00" * 18 + b"\x01\x00"


def verify(data):
    if len(data) != 160:
        return False
    h, r, s, x, y = (int.from_bytes(data[i:i + 32], "big") for i in range(0, 160, 32))
    if not (0 < r < N and 0 < s < N):
        return False
    try:
        key = ec.EllipticCurvePublicNumbers(x, y, ec.SECP256R1()).public_key()
        key.verify(encode_dss_signature(r, s), h.to_bytes(32, "big"),
                   ec.ECDSA(Prehashed(hashes.SHA256())))
        return True
    except (InvalidSignature, ValueError):
        return False


def _precompile(computation):
    ok = verify(computation.msg.data_as_bytes)
    computation.output = (1).to_bytes(32, "big") if ok else b""
    return computation


def install():
    register_raw_precompile(ADDRESS, _precompile, force=True)


def keypair(seed):
    key = ec.derive_private_key(seed, ec.SECP256R1())
    pub = key.public_key().public_numbers()
    return key, pub.x.to_bytes(32, "big"), pub.y.to_bytes(32, "big")


def sign(key, digest):
    # RFC 6979: the same key and digest give the same signature, run after run.
    alg = ec.ECDSA(Prehashed(hashes.SHA256()), deterministic_signing=True)
    r, s = decode_dss_signature(key.sign(digest, alg))
    return r.to_bytes(32, "big"), s.to_bytes(32, "big")
