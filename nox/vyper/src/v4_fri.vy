# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The radix-8 FRI query checks of a nox_verify v4 attestation proof
@notice For each query and each layer, the fold group read from calldata is
        folded three halvings under beta, beta^2 and beta^4 at the layer
        coset points, and must equal its slot in the group of the next layer or,
        after the last layer, the final polynomial at the query final
        point, as `fri_verify_ext_seeded_ground` checks (NON-OS/STARKs at
        a41bb8bb0dac). Refuses with "fri". The groups' Merkle openings and
        the challenges are other units'; this one verifies no proof by
        itself.
"""

import v4_decode
import v4_transcript

P: constant(uint256) = 18446744069414584321
INV2: constant(uint256) = 9223372034707292161
INV7: constant(uint256) = 2635249152773512046
LOG_N: constant(uint256) = 23
N: constant(uint256) = 8388608
N_FINAL: constant(uint256) = 256
# omega^(2^k) for the 2^23-th root of unity omega = 7^((p - 1) / 2^23).
OMEGA_2K: constant(uint256[23]) = [16905767614792059275, 5416168637041100469, 17654865857378133588, 3511170319078647661, 18146160046829613826, 9306717745644682924, 12380578893860276750, 6115771955107415310, 17776499369601055404, 16207902636198568418, 1532612707718625687, 17492915097719143606, 455906449640507599, 11353340290879379826, 1803076106186727246, 13797081185216407910, 17870292113338400769, 549755813888, 70368744161280, 17293822564807737345, 18446744069397807105, 281474976710656, 18446744069414584320]
# zeta^-j for zeta = omega^(2^20), the eighth root of unity that steps a
# fold the slots of the group: the point of slot j is slot 0 times zeta^j.
ZETA_INV: constant(uint256[4]) = [1, 1099511627520, 18446462594437873665, 16777216]


@internal
@pure
def _omega(e: uint256) -> uint256:
    r: uint256 = 1
    for k: uint256 in range(LOG_N):
        if (e >> k) & 1 == 1:
            r = uint256_mulmod(r, OMEGA_2K[k], P)
    return r


@internal
@pure
def _square(x: uint256, times: uint256) -> uint256:
    r: uint256 = x
    for _: uint256 in range(times, bound=LOG_N):
        r = uint256_mulmod(r, r, P)
    return r


@internal
@pure
def _mul(a: uint256[2], b: uint256[2]) -> uint256[2]:
    return [uint256_addmod(uint256_mulmod(a[0], b[0], P), uint256_mulmod(7, uint256_mulmod(a[1], b[1], P), P), P),
            uint256_addmod(uint256_mulmod(a[0], b[1], P), uint256_mulmod(a[1], b[0], P), P)]


@internal
@pure
def _fold(a: uint256[2], b: uint256[2], xinv: uint256, beta: uint256[2]) -> uint256[2]:
    """(a + b) / 2 + beta (a - b) / (2 x)."""
    h: uint256 = uint256_mulmod(INV2, xinv, P)
    odd: uint256[2] = [uint256_mulmod(uint256_addmod(a[0], P - b[0], P), h, P),
                       uint256_mulmod(uint256_addmod(a[1], P - b[1], P), h, P)]
    t: uint256[2] = self._mul(beta, odd)
    return [uint256_addmod(uint256_mulmod(a[0] + b[0], INV2, P), t[0], P),
            uint256_addmod(uint256_mulmod(a[1] + b[1], INV2, P), t[1], P)]


@internal
@view
def _group(at: uint256) -> uint256[2][8]:
    g: uint256[2][8] = empty(uint256[2][8])
    for j: uint256 in range(8):
        g[j] = [v4_decode._u64(at + 16 * j), v4_decode._u64(at + 16 * j + 8)]
    return g


@internal
@view
def _check(L: v4_decode.Layout, folds: uint256[2][v4_transcript.N_LAYERS],
           positions: uint256[v4_transcript.N_Q]):
    assert L.n_layers == v4_transcript.N_LAYERS and L.n_final == N_FINAL, "fri"
    # The final layer coefficients, highest first, each lane apart.
    f0: uint256[N_FINAL] = empty(uint256[N_FINAL])
    f1: uint256[N_FINAL] = empty(uint256[N_FINAL])
    for c: uint256 in range(N_FINAL):
        at: uint256 = L.final_layer + 16 * (N_FINAL - 1 - c)
        f0[c] = v4_decode._u64(at)
        f1[c] = v4_decode._u64(at + 8)
    n_folds: uint256 = 3 * v4_transcript.N_LAYERS

    for k: uint256 in range(v4_transcript.N_Q):
        q: uint256 = positions[k]
        base: uint256 = L.fri_queries + k * v4_transcript.N_LAYERS * 128
        vals: uint256[2][8] = self._group(base)
        for m: uint256 in range(v4_transcript.N_LAYERS):
            stride: uint256 = N >> (3 * m + 3)
            i: uint256 = q % stride
            # The point of Slot 0 is (7 omega^i)^(2^(3m)); only its inverse is used.
            xinv: uint256 = uint256_mulmod(INV7, self._omega((N - i) % N), P)
            xinv = self._square(xinv, 3 * m)
            beta: uint256[2] = folds[m]
            for l: uint256 in range(3):
                for j: uint256 in range(4 >> l, bound=4):
                    vals[j] = self._fold(vals[j], vals[j + (4 >> l)],
                                         uint256_mulmod(xinv, ZETA_INV[j << l], P), beta)
                xinv = uint256_mulmod(xinv, xinv, P)
                beta = self._mul(beta, beta)
            if m + 1 < v4_transcript.N_LAYERS:
                nxt: uint256[2][8] = self._group(base + (m + 1) * 128)
                slot: uint256 = (i // (stride >> 3)) % 8
                assert vals[0][0] == nxt[slot][0] and vals[0][1] == nxt[slot][1], "fri"
                vals = nxt
            else:
                x: uint256 = self._square(uint256_mulmod(7, self._omega(q % (N >> n_folds)), P), n_folds)
                a0: uint256 = 0
                a1: uint256 = 0
                for c: uint256 in range(N_FINAL):
                    a0 = uint256_addmod(uint256_mulmod(a0, x, P), f0[c], P)
                    a1 = uint256_addmod(uint256_mulmod(a1, x, P), f1[c], P)
                assert vals[0][0] == a0 and vals[0][1] == a1, "fri"
