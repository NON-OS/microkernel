# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The DEEP consistency check of a nox_verify v4 attestation proof
@notice At each query p, with x = 7 omega^p, the DEEP combination of the
        row, the composition value and the periodic row, all read from
        calldata, must equal the value FRI layer zero opens at p, as
        `verify_rounds` checks after the FRI (NON-OS/STARKs at
        a41bb8bb0dac). The mask pair is v4: column 32 of each frame row
        must be zero, and its coefficient is X times column that of 31, X^2 = 7.
        The sum is regrouped without changing it: the frame terms
        and the composition and periodic claims, which do not depend on p,
        are summed once; each window row then needs one denominator, and
        the check is cross-multiplied by both, so no inverse is taken. A
        denominator of zero, x equal to z or z g (z in F_p, chance 2^-64),
        is refused here where v4 would take zero as its inverse. Refuses with
        "deep". The value at z of the composition is the composition
        those of unit; this one verifies no proof by itself.
"""

import v4_decode
import v4_transcript
import v4_fri

P: constant(uint256) = 18446744069414584321
WIDTH: constant(uint256) = 33
MASK_A: constant(uint256) = 31
MASK_B: constant(uint256) = 32
# omega^(2^9): the generator of the trace domain, 2^14 points.
G: constant(uint256) = 16207902636198568418
FRAME: constant(uint256) = 2 * WIDTH
TERMS: constant(uint256) = FRAME + 1 + v4_transcript.N_PERIODIC


@internal
@view
def _fp2(at: uint256) -> uint256[2]:
    return [v4_decode._u64(at), v4_decode._u64(at + 8)]


@internal
@pure
def _neg(a: uint256[2]) -> uint256[2]:
    return [(P - a[0]) % P, (P - a[1]) % P]


@internal
@pure
def _add(a: uint256[2], b: uint256[2]) -> uint256[2]:
    return [uint256_addmod(a[0], b[0], P), uint256_addmod(a[1], b[1], P)]


@internal
@view
def _constants(L: v4_decode.Layout, d: uint256[2][TERMS], comp_z: uint256[2]) -> uint256[2][2]:
    """Per window row, the sum of its coefficients times the frame; row 0
    also carries the composition and periodic claims at z."""
    k: uint256[2][2] = empty(uint256[2][2])
    for i: uint256 in range(FRAME):
        k[i // WIDTH] = self._add(k[i // WIDTH], v4_fri._mul(d[i], self._fp2(L.ood + 16 * i)))
    k[0] = self._add(k[0], v4_fri._mul(d[FRAME], comp_z))
    for i: uint256 in range(v4_transcript.N_PERIODIC):
        k[0] = self._add(k[0], v4_fri._mul(d[FRAME + 1 + i], self._fp2(L.periodic_z + 16 * i)))
    return k


@internal
@view
def _check(L: v4_decode.Layout, c: v4_transcript.Challenges, comp_z: uint256[2]):
    d: uint256[2][TERMS] = empty(uint256[2][TERMS])
    for i: uint256 in range(TERMS):
        d[i] = [c.deep[2 * i], c.deep[2 * i + 1]]
    for r: uint256 in range(2):
        assert v4_decode._u64(L.ood + 16 * (r * WIDTH + MASK_B)) == 0, "deep"
        assert v4_decode._u64(L.ood + 16 * (r * WIDTH + MASK_B) + 8) == 0, "deep"
        a: uint256[2] = d[r * WIDTH + MASK_A]
        d[r * WIDTH + MASK_B] = [uint256_mulmod(7, a[1], P), a[0]]
    k: uint256[2][2] = self._constants(L, d, comp_z)
    zg: uint256[2] = [uint256_mulmod(c.z[0], G, P), uint256_mulmod(c.z[1], G, P)]
    row_bytes: uint256 = 8 * WIDTH + 16

    for q: uint256 in range(v4_transcript.N_Q):
        p: uint256 = c.positions[q]
        row: uint256 = L.queries + q * row_bytes
        # Each lane a sum of products below 2^128, under 2^136 in all.
        s: uint256[2][2] = empty(uint256[2][2])
        for i: uint256 in range(FRAME):
            t: uint256 = v4_decode._u64(row + 8 * (i % WIDTH))
            s[i // WIDTH][0] = unsafe_add(s[i // WIDTH][0], unsafe_mul(d[i][0], t))
            s[i // WIDTH][1] = unsafe_add(s[i // WIDTH][1], unsafe_mul(d[i][1], t))
        for i: uint256 in range(v4_transcript.N_PERIODIC):
            t: uint256 = v4_decode._u64(L.openings + 8 * (q * v4_transcript.N_PERIODIC + i))
            s[0][0] = unsafe_add(s[0][0], unsafe_mul(d[FRAME + 1 + i][0], t))
            s[0][1] = unsafe_add(s[0][1], unsafe_mul(d[FRAME + 1 + i][1], t))
        e: uint256[2] = v4_fri._mul(d[FRAME], self._fp2(row + 8 * WIDTH))
        s0: uint256[2] = self._add([(s[0][0] + e[0]) % P, (s[0][1] + e[1]) % P], self._neg(k[0]))
        s1: uint256[2] = self._add([s[1][0] % P, s[1][1] % P], self._neg(k[1]))

        x: uint256 = uint256_mulmod(7, v4_fri._omega(p), P)
        d0: uint256[2] = [uint256_addmod(x, P - c.z[0], P), (P - c.z[1]) % P]
        d1: uint256[2] = [uint256_addmod(x, P - zg[0], P), (P - zg[1]) % P]
        assert d0[0] | d0[1] != 0 and d1[0] | d1[1] != 0, "deep"
        want: uint256[2] = self._fp2(L.fri_queries + q * v4_transcript.N_LAYERS * 128 + 16 * (p // (v4_fri.N >> 3)))
        lhs: uint256[2] = self._add(v4_fri._mul(s0, d1), v4_fri._mul(s1, d0))
        rhs: uint256[2] = v4_fri._mul(want, v4_fri._mul(d0, d1))
        assert lhs[0] == rhs[0] and lhs[1] == rhs[1], "deep"
