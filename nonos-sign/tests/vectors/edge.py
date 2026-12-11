# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The ed25519_edge group of the release vectors: the edge cases of the one
Ed25519 verify rule of NKA-2026-169, each checked against the reference
verifier of ed_edge.py as it is made, with the verdict and the reason the
rule gives. A fixed test seed signs them: a test key only, never a release
key. extract.py writes the group after the release vectors."""
import hashlib

from ed_curve import G, IDENT, L, add, decode, encode, eq, mul, small
from ed_edge import h, keypair, sign, verify

RULE = ("RFC 8032 decoding with y < p and no x = 0 with the sign bit set; S < L; "
        "A and R of large order; [S]B = R + [k]A without the cofactor (NKA-2026-169)")
SEED = hashlib.sha256(b"NONOS ed25519 edge vectors, test key only").digest()
T8_HEX = "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a"
NONCANON = [
    ("y3_plus_p", "f0" + "ff" * 30 + "7f", "y = 3 + p, a point of large order once reduced"),
    ("identity_y1_plus_p", "ee" + "ff" * 30 + "7f", "y = 1 + p, the identity once reduced"),
    ("y_eq_p", "ed" + "ff" * 30 + "7f", "y = p, that is y = 0 once reduced, a point of order 4"),
    ("identity_minus_zero", "01" + "00" * 30 + "80", "the identity with the sign bit set (-0)"),
    ("order2_minus_zero", "ec" + "ff" * 30 + "ff", "y = p - 1 (x = 0) with the sign bit set (-0)"),
]


class Group:
    def __init__(self):
        self.out = []

    def add(self, name, pk, msg, sig, expect, reason, note):
        got, why = verify(pk, msg, sig)
        assert got == expect and why == reason, (name, got, why)
        self.out.append({"name": name, "scheme": "ed25519", "key": pk.hex(), "message": msg.hex(),
                         "signature": sig.hex(), "expect": expect, "reason": reason, "note": note})


def ground(pk, pred, r):
    """A message for which k = H(R || A || M) mod L meets pred."""
    R = encode(mul(r, G))
    for i in range(10000):
        m = b"edge " + str(i).encode()
        k = h(R, pk, m) % L
        if pred(k):
            return m, R, k
    raise SystemExit("no message")


def scalar(n):
    return n.to_bytes(32, "little")


def torsion():
    t8 = decode(bytes.fromhex(T8_HEX))
    assert t8 is not None and small(t8) and not eq(mul(4, t8), IDENT)
    points = [mul(i, t8) for i in range(8)]
    orders = [next(n for n in (1, 2, 4, 8) if eq(mul(n, t), IDENT)) for t in points]
    return t8, points, orders


def honest_and_encodings(g, a, prefix, pk, msg):
    sig = sign(a, prefix, pk, msg)
    R, S = sig[:32], int.from_bytes(sig[32:], "little")
    g.add("honest", pk, msg, sig, True, "accepted", "a signature by the test key")
    for name, s2, note in [("s_eq_l", L, "S = L"), ("s_plus_l", S + L, "S + L, the same S mod L"),
                           ("s_max", 2**256 - 1, "S = 2^256 - 1")]:
        g.add(name, pk, msg, R + scalar(s2), False, "S >= L", note)
    for name, enc, note in NONCANON:
        e = bytes.fromhex(enc)
        g.add("r_" + name, pk, msg, e + sig[32:], False, "R encoding", note + ", as R")
        g.add("a_" + name, e, msg, sig, False, "A encoding", note + ", as A")
    return S


def small_order(g, a, pk, msg, S, points, orders):
    for i, t in enumerate(points):
        enc, o = encode(t), orders[i]
        k = h(enc, pk, msg) % L
        s_r = (k * a) % L if o == 1 else S
        g.add(f"r_small_order_{i}", pk, msg, enc + scalar(s_r), False, "R small order",
              f"R = [{i}]T8, order {o}" + (", S = k a so the equation holds" if o == 1 else ""))
        r = h(b"edge r", enc) % L
        m, Rr, _ = ground(enc, lambda k: k % o == 0, r)
        g.add(f"a_small_order_{i}", enc, m, Rr + scalar(r), False, "A small order",
              f"A = [{i}]T8, order {o}, k = 0 mod {o} so the equation holds")


def mixed(g, a, pk, msg, t8):
    Am = encode(add(mul(a, G), t8))
    r = h(b"edge mixed", Am) % L
    m, Rr, k = ground(Am, lambda k: k % 8 == 0, r)
    g.add("a_mixed_k0", Am, m, Rr + scalar((r + k * a) % L), True, "accepted",
          "A = [a]B + T8, k = 0 mod 8: the cofactorless equation holds; accept")
    m, Rr, k = ground(Am, lambda k: k % 8 != 0, r)
    g.add("a_mixed_knot0", Am, m, Rr + scalar((r + k * a) % L), False, "equation",
          "A = [a]B + T8, k != 0 mod 8: only a cofactored verifier accepts")
    r = h(b"edge mixed r", pk) % L
    Rm = encode(add(mul(r, G), t8))
    k = h(Rm, pk, msg) % L
    g.add("r_mixed", pk, msg, Rm + scalar((r + k * a) % L), False, "equation",
          "R = [r]B + T8: only a cofactored verifier accepts")


def group():
    """The group as extract.py writes it: the rule, the test seed and the
    vectors, two accepted and 31 refused."""
    g = Group()
    a, prefix, pk = keypair(SEED)
    msg = b"NONOS edge vector"
    t8, points, orders = torsion()
    S = honest_and_encodings(g, a, prefix, pk, msg)
    small_order(g, a, pk, msg, S, points, orders)
    mixed(g, a, pk, msg, t8)
    return {"rule": RULE, "test_seed": SEED.hex(), "test_seed_note": "test key only, never a release key",
            "vectors": g.out}
