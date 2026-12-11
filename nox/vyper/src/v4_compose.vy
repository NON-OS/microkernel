# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The composition value at z of a nox_verify v4 attestation proof
@notice `compose_ext` of NON-OS/STARKs at a41bb8bb0dac: the image
        transition outputs at z, times the exempt factor (z - g^(t-1)) over
        z^t - 1, and each boundary (frame value - expected) over
        (z - its row point), batched by the powers of alpha. The 17
        denominators are inverted together, with one exponentiation. A
        denominator of zero (z a point of the trace domain, which lies in
        F_p) is refused, where v4 would take zero as its inverse. Refuses
        with "compose". Verifies no proof by itself.
"""

import v4_decode
import v4_fri
import v4_program
import v4_transcript

P: constant(uint256) = 18446744069414584321
LOG_T: constant(uint256) = 14
DENS: constant(uint256) = v4_program.N_BND + 1


@internal
@pure
def _inv_base(a: uint256) -> uint256:
    """a^(p - 2), by the bits of p - 2 from the top."""
    r: uint256 = 1
    for k: uint256 in range(64):
        r = uint256_mulmod(r, r, P)
        if ((P - 2) >> (63 - k)) & 1 == 1:
            r = uint256_mulmod(r, a, P)
    return r


@internal
@pure
def _invert(d: uint256[2][DENS]) -> uint256[2][DENS]:
    """Every inverse at once: each Fp2 value norm a0^2 - 7 a1^2, the
    norms inverted by prefix products, then (a0, -a1) / norm."""
    n: uint256[DENS] = empty(uint256[DENS])
    pre: uint256[DENS] = empty(uint256[DENS])
    acc: uint256 = 1
    for i: uint256 in range(DENS):
        n[i] = uint256_addmod(uint256_mulmod(d[i][0], d[i][0], P),
                              P - uint256_mulmod(7, uint256_mulmod(d[i][1], d[i][1], P), P), P)
        assert n[i] != 0, "compose"
        pre[i] = acc
        acc = uint256_mulmod(acc, n[i], P)
    inv: uint256 = self._inv_base(acc)
    out: uint256[2][DENS] = empty(uint256[2][DENS])
    for r: uint256 in range(DENS):
        i: uint256 = DENS - 1 - r
        ni: uint256 = uint256_mulmod(inv, pre[i], P)
        inv = uint256_mulmod(inv, n[i], P)
        out[i] = [uint256_mulmod(d[i][0], ni, P), uint256_mulmod((P - d[i][1]) % P, ni, P)]
    return out


@internal
@view
def _compose(img: uint256, L: v4_decode.Layout, c: v4_transcript.Challenges,
             words: DynArray[uint256, 64]) -> uint256[2]:
    e: v4_program.Evaluated = v4_program._eval(img, L, c, words)
    z: uint256[2] = c.z
    zt: uint256[2] = z
    for _: uint256 in range(LOG_T):
        zt = v4_fri._mul(zt, zt)
    d: uint256[2][DENS] = empty(uint256[2][DENS])
    d[0] = [uint256_addmod(zt[0], P - 1, P), zt[1]]
    for j: uint256 in range(v4_program.N_BND):
        d[j + 1] = [uint256_addmod(z[0], P - e.point[j], P), z[1]]
    inv: uint256[2][DENS] = self._invert(d)

    scale: uint256[2] = v4_fri._mul([uint256_addmod(z[0], P - e.exempt, P), z[1]], inv[0])
    acc: uint256[2] = [0, 0]
    power: uint256[2] = [1, 0]
    for k: uint256 in range(v4_program.N_OUT):
        t: uint256[2] = v4_fri._mul(power, v4_fri._mul(e.out[k], scale))
        acc = [uint256_addmod(acc[0], t[0], P), uint256_addmod(acc[1], t[1], P)]
        power = v4_fri._mul(power, c.alpha)
    for j: uint256 in range(v4_program.N_BND):
        at: uint256 = L.ood + 16 * e.col[j]
        diff: uint256[2] = [uint256_addmod(v4_decode._u64(at), P - e.expected[j], P), v4_decode._u64(at + 8)]
        t: uint256[2] = v4_fri._mul(power, v4_fri._mul(diff, inv[j + 1]))
        acc = [uint256_addmod(acc[0], t[0], P), uint256_addmod(acc[1], t[1], P)]
        power = v4_fri._mul(power, c.alpha)
    return acc
