# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title BLAKE3 of one chunk
@notice The BLAKE3 hash (32 bytes) of an input of at most 1024 bytes, one
        chunk: each 64-byte block compressed in turn from the IV, the first
        flagged CHUNK_START and the last CHUNK_END and ROOT. It is what a
        NØNOS kernel folds into its TPM quote qualifyingData
        (src/security/attest_doc/binding.rs), 94 bytes, two blocks.
        Refuses with "too long" a longer input.
"""

MAX_INPUT: constant(uint256) = 1024
M32: constant(uint256) = 4294967295
CHUNK_START: constant(uint256) = 1
CHUNK_END: constant(uint256) = 2
ROOT: constant(uint256) = 8
IV: constant(uint256[8]) = [1779033703, 3144134277, 1013904242, 2773480762,
                            1359893119, 2600822924, 528734635, 1541459225]
PERM: constant(uint256[16]) = [2, 6, 3, 10, 7, 0, 4, 13, 1, 11, 12, 5, 9, 14, 15, 8]


@internal
@pure
def _compress(cv: uint256[8], words: uint256[16], block_len: uint256, flags: uint256) -> uint256[8]:
    """One compression at chunk counter 0; the first eight output words.
    The state is sixteen local words; each round applies G to the four
    columns, then the four diagonals, written out, then permutes the
    message words."""
    v0: uint256 = cv[0]
    v1: uint256 = cv[1]
    v2: uint256 = cv[2]
    v3: uint256 = cv[3]
    v4: uint256 = cv[4]
    v5: uint256 = cv[5]
    v6: uint256 = cv[6]
    v7: uint256 = cv[7]
    v8: uint256 = IV[0]
    v9: uint256 = IV[1]
    v10: uint256 = IV[2]
    v11: uint256 = IV[3]
    v12: uint256 = 0
    v13: uint256 = 0
    v14: uint256 = block_len
    v15: uint256 = flags
    t: uint256 = 0
    m: uint256[16] = words
    for r: uint256 in range(7):
        v0 = (v0 + v4 + m[0]) & M32
        t = v12 ^ v0
        v12 = ((t >> 16) | (t << 16)) & M32
        v8 = (v8 + v12) & M32
        t = v4 ^ v8
        v4 = ((t >> 12) | (t << 20)) & M32
        v0 = (v0 + v4 + m[1]) & M32
        t = v12 ^ v0
        v12 = ((t >> 8) | (t << 24)) & M32
        v8 = (v8 + v12) & M32
        t = v4 ^ v8
        v4 = ((t >> 7) | (t << 25)) & M32
        v1 = (v1 + v5 + m[2]) & M32
        t = v13 ^ v1
        v13 = ((t >> 16) | (t << 16)) & M32
        v9 = (v9 + v13) & M32
        t = v5 ^ v9
        v5 = ((t >> 12) | (t << 20)) & M32
        v1 = (v1 + v5 + m[3]) & M32
        t = v13 ^ v1
        v13 = ((t >> 8) | (t << 24)) & M32
        v9 = (v9 + v13) & M32
        t = v5 ^ v9
        v5 = ((t >> 7) | (t << 25)) & M32
        v2 = (v2 + v6 + m[4]) & M32
        t = v14 ^ v2
        v14 = ((t >> 16) | (t << 16)) & M32
        v10 = (v10 + v14) & M32
        t = v6 ^ v10
        v6 = ((t >> 12) | (t << 20)) & M32
        v2 = (v2 + v6 + m[5]) & M32
        t = v14 ^ v2
        v14 = ((t >> 8) | (t << 24)) & M32
        v10 = (v10 + v14) & M32
        t = v6 ^ v10
        v6 = ((t >> 7) | (t << 25)) & M32
        v3 = (v3 + v7 + m[6]) & M32
        t = v15 ^ v3
        v15 = ((t >> 16) | (t << 16)) & M32
        v11 = (v11 + v15) & M32
        t = v7 ^ v11
        v7 = ((t >> 12) | (t << 20)) & M32
        v3 = (v3 + v7 + m[7]) & M32
        t = v15 ^ v3
        v15 = ((t >> 8) | (t << 24)) & M32
        v11 = (v11 + v15) & M32
        t = v7 ^ v11
        v7 = ((t >> 7) | (t << 25)) & M32
        v0 = (v0 + v5 + m[8]) & M32
        t = v15 ^ v0
        v15 = ((t >> 16) | (t << 16)) & M32
        v10 = (v10 + v15) & M32
        t = v5 ^ v10
        v5 = ((t >> 12) | (t << 20)) & M32
        v0 = (v0 + v5 + m[9]) & M32
        t = v15 ^ v0
        v15 = ((t >> 8) | (t << 24)) & M32
        v10 = (v10 + v15) & M32
        t = v5 ^ v10
        v5 = ((t >> 7) | (t << 25)) & M32
        v1 = (v1 + v6 + m[10]) & M32
        t = v12 ^ v1
        v12 = ((t >> 16) | (t << 16)) & M32
        v11 = (v11 + v12) & M32
        t = v6 ^ v11
        v6 = ((t >> 12) | (t << 20)) & M32
        v1 = (v1 + v6 + m[11]) & M32
        t = v12 ^ v1
        v12 = ((t >> 8) | (t << 24)) & M32
        v11 = (v11 + v12) & M32
        t = v6 ^ v11
        v6 = ((t >> 7) | (t << 25)) & M32
        v2 = (v2 + v7 + m[12]) & M32
        t = v13 ^ v2
        v13 = ((t >> 16) | (t << 16)) & M32
        v8 = (v8 + v13) & M32
        t = v7 ^ v8
        v7 = ((t >> 12) | (t << 20)) & M32
        v2 = (v2 + v7 + m[13]) & M32
        t = v13 ^ v2
        v13 = ((t >> 8) | (t << 24)) & M32
        v8 = (v8 + v13) & M32
        t = v7 ^ v8
        v7 = ((t >> 7) | (t << 25)) & M32
        v3 = (v3 + v4 + m[14]) & M32
        t = v14 ^ v3
        v14 = ((t >> 16) | (t << 16)) & M32
        v9 = (v9 + v14) & M32
        t = v4 ^ v9
        v4 = ((t >> 12) | (t << 20)) & M32
        v3 = (v3 + v4 + m[15]) & M32
        t = v14 ^ v3
        v14 = ((t >> 8) | (t << 24)) & M32
        v9 = (v9 + v14) & M32
        t = v4 ^ v9
        v4 = ((t >> 7) | (t << 25)) & M32
        if r < 6:
            # PERM written out: indexing the constant array cost about 3,500
            # gas a round.
            m = [m[2], m[6], m[3], m[10], m[7], m[0], m[4], m[13],
                 m[1], m[11], m[12], m[5], m[9], m[14], m[15], m[8]]
    return [v0 ^ v8, v1 ^ v9, v2 ^ v10, v3 ^ v11, v4 ^ v12, v5 ^ v13, v6 ^ v14, v7 ^ v15]


@internal
@pure
def _le32(b: Bytes[1088], at: uint256) -> uint256:
    """Four bytes at `at`, little endian."""
    x: uint256 = convert(slice(b, at, 4), uint256)
    return ((x & 255) << 24) | ((x & 65280) << 8) | ((x >> 8) & 65280) | (x >> 24)


@internal
@pure
def _hash(input: Bytes[MAX_INPUT]) -> bytes32:
    n: uint256 = len(input)
    assert n <= MAX_INPUT, "too long"
    padded: Bytes[1088] = concat(input, empty(bytes32), empty(bytes32))
    blocks: uint256 = max((n + 63) // 64, 1)
    cv: uint256[8] = IV
    for b: uint256 in range(blocks, bound=16):
        words: uint256[16] = empty(uint256[16])
        for i: uint256 in range(16):
            words[i] = self._le32(padded, 64 * b + 4 * i)
        flags: uint256 = 0
        if b == 0:
            flags |= CHUNK_START
        if b == blocks - 1:
            flags |= CHUNK_END | ROOT
        cv = self._compress(cv, words, min(n - 64 * b, 64) if n > 64 * b else 0, flags)
    out: uint256 = 0
    for i: uint256 in range(8):
        w: uint256 = cv[i]
        le: uint256 = ((w & 255) << 24) | ((w & 65280) << 8) | ((w >> 8) & 65280) | (w >> 24)
        out |= le << (224 - 32 * i)
    return convert(out, bytes32)
