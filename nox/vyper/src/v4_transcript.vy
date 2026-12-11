# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The format-7 transcript of a nox_verify v4 attestation proof
@notice Every absorb, grind and draw of docs/17-transcript.md (NON-OS/STARKs
        at a41bb8bb0dac) in its order, over the proof read in place from
        calldata: the challenges beta, gamma, alpha and z, the DEEP
        coefficients, the fold challenges and the query positions. Draws
        are exact (docs/15): a lane at or above p is refused and the next
        taken. Refuses with "grind" a DEEP, fold or query nonce that misses
        its bits, and with "shape" a proof whose counts are not the
        those of attestation statement. Verifies no proof by itself.
"""

import v4_decode

P: constant(uint256) = 18446744069414584321
LOG_N: constant(uint256) = 23
DEEP_BITS: constant(uint256) = 19
COMMIT_BITS: constant(uint256) = 21
CHUNK_BITS: constant(uint256) = 25
CHUNKS: constant(uint256) = 8
SHAPE: constant(uint256) = 4
# The counts of the attestation statement: 9 public words, 66 frame values, 22
# periodic claims, 3 fold layers, a final layer of 256, 26 queries.
WORDS: constant(uint256) = 9
N_OOD: constant(uint256) = 66
N_PERIODIC: constant(uint256) = 22
N_LAYERS: constant(uint256) = 3
N_FINAL: constant(uint256) = 256
N_Q: constant(uint256) = 26
# One coefficient per DEEP term (the frame, the composition, the periodic
# claims), two lanes each.
DEEP_LANES: constant(uint256) = 2 * (N_OOD + 1 + N_PERIODIC)

struct Challenges:
    beta: uint256[2]
    gamma: uint256[2]
    alpha: uint256[2]
    z: uint256[2]
    deep: uint256[DEEP_LANES]
    folds: uint256[2][N_LAYERS]
    positions: uint256[N_Q]


@internal
@pure
def _mix(tag: Bytes[1], s: bytes32) -> bytes32:
    return keccak256(concat(tag, s))


@internal
@pure
def _lane(s: bytes32, j: uint256) -> uint256:
    """Lane `j` of a state, its 8 bytes read little endian."""
    return v4_decode._bswap64((convert(s, uint256) >> (192 - 64 * j)) & 18446744073709551615)


@internal
@pure
def _fp2(tag: Bytes[1], s: bytes32) -> (uint256[2], bytes32):
    """One F_p^2 challenge: an exact stream of two accepted lanes."""
    out: uint256[2] = empty(uint256[2])
    st: bytes32 = s
    got: uint256 = 0
    for _: uint256 in range(8):
        st = self._mix(tag, st)
        for j: uint256 in range(4):
            w: uint256 = self._lane(st, j)
            if w < P and got < 2:
                out[got] = w
                got += 1
        if got == 2:
            return out, st
    # 32 lanes all refused, chance below 2^-990: refused here, drawn on by Rust.
    raise "draw"


@internal
@view
def _pow(s: bytes32, at: uint256, bits: uint256) -> bytes32:
    """The nonce at `at` must give the state `bits` leading zero bits in
    its first lane; the state then absorbs it, which is the same hash."""
    h: bytes32 = keccak256(concat(b"\x05", s, slice(msg.data, at, 8)))
    assert self._lane(h, 0) >> (64 - bits) == 0, "grind"
    return h


@internal
@pure
def _words(s: bytes32, words: DynArray[uint256, 64]) -> bytes32:
    """Absorb the public words as one vector, 8 little endian bytes each."""
    c: uint256[3] = empty(uint256[3])
    for k: uint256 in range(WORDS):
        c[k // 4] |= v4_decode._bswap64(words[k]) << (192 - 64 * (k % 4))
    return keccak256(concat(b"\x02", s, convert(c[0], bytes32), convert(c[1], bytes32),
                            slice(convert(c[2], bytes32), 0, 8)))


@internal
@view
def _digest(s: bytes32, at: uint256) -> bytes32:
    return keccak256(concat(b"\x01", s, slice(msg.data, at, 32)))


@internal
@view
def _replay(L: v4_decode.Layout, words: DynArray[uint256, 64]) -> Challenges:
    assert len(words) == WORDS and L.n_ood == N_OOD and L.n_periodic == N_PERIODIC, "shape"
    assert L.n_layers == N_LAYERS and L.n_final == N_FINAL and L.n_q == N_Q, "shape"
    c: Challenges = empty(Challenges)
    s: bytes32 = self._words(keccak256(b"NONOS-STARK-EXT"), words)
    s = self._digest(s, L.trace_root)
    c.beta, s = self._fp2(b"\x06", s)
    c.gamma, s = self._fp2(b"\x06", s)
    s = self._digest(s, L.perm_root)
    c.alpha, s = self._fp2(b"\x06", s)
    s = self._digest(s, L.comp_root)
    c.z, s = self._fp2(b"\x06", s)
    s = keccak256(concat(b"\x02", s, slice(msg.data, L.ood, 16 * N_OOD)))
    s = keccak256(concat(b"\x02", s, slice(msg.data, L.periodic_z, 16 * N_PERIODIC)))
    s = self._pow(s, L.deep_nonce, DEEP_BITS)

    got: uint256 = 0
    for _: uint256 in range(DEEP_LANES // 4 + 8):
        s = self._mix(b"\x09", s)
        for j: uint256 in range(4):
            w: uint256 = self._lane(s, j)
            if w < P and got < DEEP_LANES:
                c.deep[got] = w
                got += 1
        if got == DEEP_LANES:
            break
    assert got == DEEP_LANES, "draw"
    seed: bytes32 = self._mix(b"\x08", s)

    f: bytes32 = keccak256(concat(b"\x01", keccak256(b"NONOS-STARK-FRI-EXT"), seed))
    for m: uint256 in range(N_LAYERS):
        f = self._digest(f, L.roots + 32 * m)
        f = self._pow(f, L.pow + 8 * (CHUNKS + m), COMMIT_BITS)
        c.folds[m], f = self._fp2(b"\x06", f)
    f = keccak256(concat(b"\x02", f, slice(msg.data, L.final_layer, 16 * N_FINAL)))
    f = keccak256(concat(b"\x0a", f, b"\x04"))
    for k: uint256 in range(CHUNKS):
        f = self._pow(f, L.pow + 8 * k, CHUNK_BITS)
    for k: uint256 in range(N_Q):
        f = self._mix(b"\x04", f)
        c.positions[k] = self._lane(f, 0) & ((1 << LOG_N) - 1)
    return c
