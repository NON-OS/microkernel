# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title v4_decode
@notice The format-7 decoder of a `nox_verify` v4 proof (NON-OS/STARKs at
        a41bb8bb0dac, stark_proofs/src/proof_wire/shared.rs,
        `deserialize_rounds_shared`). It reads the proof where it lies in
        `msg.data`, never copying it, checks what the Rust reader checks
        (every count fits the bytes left, every field word below p, the row
        width those of the statement, the proof consumed exactly) and returns each
        the offset of the section for the units that read them. It refuses with
        "encoding", and also beyond its fixed bounds, which the attestation
        proofs sit well inside. It verifies no proof by itself.
"""

P: constant(uint256) = 18446744069414584321
HEADER: constant(uint256) = 40
DIGEST: constant(uint256) = 32
FOLD: constant(uint256) = 8
MAX_LAYERS: constant(uint256) = 8
MAX_STREAMS: constant(uint256) = 12
MAX_FIELD_WORDS: constant(uint256) = 16384
# Byte-swap masks for 64-bit words (decimal: hex literals are bytes in Vyper).
M8: constant(uint256) = 71777214294589695
M16: constant(uint256) = 281470681808895
M32: constant(uint256) = 4294967295


struct Layout:
    perm_root: uint256
    region_width: uint256
    trace_root: uint256
    comp_root: uint256
    ood: uint256
    n_ood: uint256
    roots: uint256
    n_layers: uint256
    final_layer: uint256
    n_final: uint256
    fri_queries: uint256
    n_q: uint256
    pow: uint256
    row_width: uint256
    queries: uint256
    periodic_z: uint256
    n_periodic: uint256
    deep_nonce: uint256
    openings: uint256
    stream_at: uint256[MAX_STREAMS]
    stream_len: uint256[MAX_STREAMS]


@internal
@pure
def _bswap64(x: uint256) -> uint256:
    y: uint256 = ((x & M8) << 8) | ((x >> 8) & M8)
    y = ((y & M16) << 16) | ((y >> 16) & M16)
    return ((y & M32) << 32) | (y >> 32)


@internal
@view
def _u32(at: uint256) -> uint256:
    x: uint256 = convert(slice(msg.data, at, 4), uint256)
    return ((x & 255) << 24) | ((x & 65280) << 8) | ((x >> 8) & 65280) | (x >> 24)


@internal
@view
def _u64(at: uint256) -> uint256:
    return self._bswap64(convert(slice(msg.data, at, 8), uint256))


@internal
@view
def _fields(at: uint256, n: uint256, end: uint256) -> uint256:
    """Check `n` field words from `at` are each below p; the offset after."""
    assert n <= MAX_FIELD_WORDS and at + 8 * n <= end, "encoding"
    for i: uint256 in range(n, bound=MAX_FIELD_WORDS):
        assert self._u64(at + 8 * i) < P, "encoding"
    return at + 8 * n


@internal
@view
def _count(at: uint256, each: uint256, end: uint256) -> uint256:
    """A count of items at least `each` bytes, refused if they cannot fit."""
    assert at + 4 <= end, "encoding"
    n: uint256 = self._u32(at)
    assert n <= (end - at - 4) // each, "encoding"
    return n


@internal
@view
def _decode(base: uint256, length: uint256, trace_width: uint256, grind_chunks: uint256,
            commit_grind: bool) -> Layout:
    """
    @notice Decode the proof lying at `msg.data[base : base + length]`, its
            header already checked. Offsets returned are into `msg.data`.
    """
    end: uint256 = base + length
    L: Layout = empty(Layout)
    i: uint256 = base + HEADER
    assert i + DIGEST + 4 + 2 * DIGEST <= end, "encoding"
    L.perm_root = i
    L.region_width = self._u32(i + DIGEST)
    L.trace_root = i + DIGEST + 4
    L.comp_root = L.trace_root + DIGEST
    i = L.comp_root + DIGEST
    L.n_ood = self._count(i, 16, end)
    L.ood = i + 4
    i = self._fields(L.ood, 2 * L.n_ood, end)
    L.n_layers = self._count(i, DIGEST, end)
    assert L.n_layers <= MAX_LAYERS, "encoding"
    L.roots = i + 4
    i = L.roots + DIGEST * L.n_layers
    L.n_final = self._count(i, 16, end)
    L.final_layer = i + 4
    i = self._fields(L.final_layer, 2 * L.n_final, end)
    L.n_q = self._count(i, 16 * FOLD * max(L.n_layers, 1), end)
    L.fri_queries = i + 4
    i = self._fields(L.fri_queries, L.n_q * L.n_layers * FOLD * 2, end)
    L.pow = i
    nonces: uint256 = max(grind_chunks, 1)
    if commit_grind:
        nonces += L.n_layers
    i += 8 * nonces
    assert i + 4 <= end, "encoding"
    L.row_width = self._u32(i)
    assert L.row_width == trace_width and L.row_width > L.region_width, "encoding"
    i += 4
    assert L.n_q * (8 * L.row_width + 16) <= end - i, "encoding"
    L.queries = i
    i = self._fields(i, L.n_q * (L.row_width + 2), end)
    L.n_periodic = self._count(i, 16, end)
    L.periodic_z = i + 4
    i = self._fields(L.periodic_z, 2 * L.n_periodic, end)
    assert i + 8 <= end, "encoding"
    L.deep_nonce = i
    i += 8
    assert L.n_q * 8 * L.n_periodic <= end - i, "encoding"
    L.openings = i
    i = self._fields(i, L.n_q * L.n_periodic, end)
    for s: uint256 in range(MAX_STREAMS):
        if s == L.n_layers + 4:
            break
        n: uint256 = self._count(i, DIGEST, end)
        L.stream_at[s] = i + 4
        L.stream_len[s] = n
        i += 4 + DIGEST * n
    assert i == end, "encoding"
    return L


@internal
@pure
def _rebase(L: Layout, old: uint256, new: uint256) -> Layout:
    """The same layout for the same proof bytes lying at `new` in another
    call calldata instead of at `old`: every offset moves, no count does."""
    R: Layout = L
    R.perm_root = L.perm_root - old + new
    R.trace_root = L.trace_root - old + new
    R.comp_root = L.comp_root - old + new
    R.ood = L.ood - old + new
    R.roots = L.roots - old + new
    R.final_layer = L.final_layer - old + new
    R.fri_queries = L.fri_queries - old + new
    R.pow = L.pow - old + new
    R.queries = L.queries - old + new
    R.periodic_z = L.periodic_z - old + new
    R.deep_nonce = L.deep_nonce - old + new
    R.openings = L.openings - old + new
    for s: uint256 in range(MAX_STREAMS):
        if s == L.n_layers + 4:
            break
        R.stream_at[s] = L.stream_at[s] - old + new
    return R
