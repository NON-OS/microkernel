# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Ed25519 edge vectors for the one verify rule of NKA-2026-169, with a
reference verifier in plain Python (RFC 8032 arithmetic).

The rule: A and R decode by RFC 8032 with the 255-bit y below p and no
x = 0 with the sign bit set; S < L; A and R of large order (refused when
[8]P is the identity); [S]B = R + [k]A without the cofactor, k =
SHA-512(R || A || M) mod L."""
import hashlib

from ed_curve import G, L, add, decode, encode, eq, mul, small


def h(*parts):
    return int.from_bytes(hashlib.sha512(b"".join(parts)).digest(), "little")


def verify(pk, msg, sig):
    """The one rule. Returns (verdict, reason)."""
    if len(pk) != 32 or len(sig) != 64:
        return False, "length"
    A, R = decode(pk), decode(sig[:32])
    s = int.from_bytes(sig[32:], "little")
    if A is None:
        return False, "A encoding"
    if R is None:
        return False, "R encoding"
    if s >= L:
        return False, "S >= L"
    if small(A):
        return False, "A small order"
    if small(R):
        return False, "R small order"
    k = h(sig[:32], pk, msg) % L
    ok = eq(mul(s, G), add(R, mul(k, A)))
    return ok, "accepted" if ok else "equation"



def keypair(seed):
    d = hashlib.sha512(seed).digest()
    a = int.from_bytes(d[:32], "little")
    a &= (1 << 254) - 8
    a |= 1 << 254
    return a, d[32:], encode(mul(a, G))


def sign(a, prefix, pk, msg):
    r = h(prefix, msg) % L
    R = encode(mul(r, G))
    k = h(R, pk, msg) % L
    return R + ((r + k * a) % L).to_bytes(32, "little")
