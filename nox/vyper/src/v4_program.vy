# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The attestation program image of nox_verify v4, evaluated at z
@notice The constraint tape and boundary list of the attestation statement
        (`spec/attest/program.bin` at NON-OS/STARKs a41bb8bb0dac), read from
        calldata. The image is first held to the keccak256 the
        statement pins, so it is exactly the image v4 `Program::parse`
        accepts, and is then run as `ProgramAir::eval` runs it: constants,
        inputs (the frame, the periodic claims, then beta and gamma
        lanes as base values) and additions, subtractions and products, in
        order. Refuses with "program" any other image. Verifies no proof by
        itself.
"""

import v4_decode
import v4_fri
import v4_transcript

P: constant(uint256) = 18446744069414584321
PROGRAM_HASH: constant(bytes32) = 0xa74b431badf6a9abaa818977b89d2571d2695239aba636464cfcebf0e94b08c1
IMAGE_LEN: constant(uint256) = 3780
# The counts of the pinned image: ops, outputs, boundaries, boundary rows.
N_OPS: constant(uint256) = 677
N_OUT: constant(uint256) = 32
N_BND: constant(uint256) = 16
N_ROWS: constant(uint256) = 11
N_FRAME: constant(uint256) = 66
# 14 header bytes, then the one exempt point.
TAPE: constant(uint256) = 22

struct Evaluated:
    out: uint256[2][N_OUT]
    exempt: uint256
    col: uint256[N_BND]
    point: uint256[N_BND]
    expected: uint256[N_BND]


@internal
@view
def _be(at: uint256, n: uint256) -> uint256:
    """`n` bytes from `at`, big endian, as the image stores its numbers."""
    if n == 1:
        return convert(slice(msg.data, at, 1), uint256)
    if n == 2:
        return convert(slice(msg.data, at, 2), uint256)
    return convert(slice(msg.data, at, 8), uint256)


@internal
@view
def _input(k: uint256, L: v4_decode.Layout, c: v4_transcript.Challenges) -> uint256[2]:
    if k < N_FRAME:
        return [v4_decode._u64(L.ood + 16 * k), v4_decode._u64(L.ood + 16 * k + 8)]
    if k < N_FRAME + v4_transcript.N_PERIODIC:
        at: uint256 = L.periodic_z + 16 * (k - N_FRAME)
        return [v4_decode._u64(at), v4_decode._u64(at + 8)]
    j: uint256 = k - N_FRAME - v4_transcript.N_PERIODIC
    if j < 2:
        return [c.beta[j], 0]
    return [c.gamma[j - 2], 0]


@internal
@view
def _eval(img: uint256, L: v4_decode.Layout, c: v4_transcript.Challenges,
          words: DynArray[uint256, 64]) -> Evaluated:
    assert keccak256(slice(msg.data, img, IMAGE_LEN)) == PROGRAM_HASH, "program"
    r: Evaluated = empty(Evaluated)
    r.exempt = self._be(img + 14, 8)
    v0: uint256[N_OPS] = empty(uint256[N_OPS])
    v1: uint256[N_OPS] = empty(uint256[N_OPS])
    at: uint256 = img + TAPE
    for i: uint256 in range(N_OPS):
        tag: uint256 = self._be(at, 1)
        if tag == 0:
            v0[i] = self._be(at + 1, 8)
            v1[i] = self._be(at + 9, 8)
            at += 17
        elif tag == 1:
            x: uint256[2] = self._input(self._be(at + 1, 2), L, c)
            v0[i] = x[0]
            v1[i] = x[1]
            at += 3
        else:
            a: uint256 = self._be(at + 1, 2)
            b: uint256 = self._be(at + 3, 2)
            at += 5
            if tag == 2:
                v0[i] = uint256_addmod(v0[a], v0[b], P)
                v1[i] = uint256_addmod(v1[a], v1[b], P)
            elif tag == 3:
                v0[i] = uint256_addmod(v0[a], P - v0[b], P)
                v1[i] = uint256_addmod(v1[a], P - v1[b], P)
            else:
                m: uint256[2] = v4_fri._mul([v0[a], v1[a]], [v0[b], v1[b]])
                v0[i] = m[0]
                v1[i] = m[1]
    for k: uint256 in range(N_OUT):
        o: uint256 = self._be(at + 2 * k, 2)
        r.out[k] = [v0[o], v1[o]]
    at += 2 * N_OUT
    rows: uint256 = at
    at += 8 * N_ROWS
    for j: uint256 in range(N_BND):
        r.col[j] = self._be(at, 1)
        r.point[j] = self._be(rows + 8 * self._be(at + 1, 2), 8)
        if self._be(at + 3, 1) == 0:
            r.expected[j] = self._be(at + 4, 8)
            at += 12
        else:
            r.expected[j] = words[self._be(at + 4, 1)]
            at += 5
    assert at == img + IMAGE_LEN, "program"
    return r
