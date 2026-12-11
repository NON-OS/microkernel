# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The tree openings of a nox_verify v4 attestation proof
@notice Every value a v4 proof opens at the query positions, authenticated
        under its committed root: the radix-8 fold group of each FRI layer, the
        trace region and permutation columns of each row, the composition
        value and the periodic row, as `air::shared_paths::fill` and the
        path checks after it do (NON-OS/STARKs at a41bb8bb0dac). The
        positions are the verifier, drawn from the transcript; this
        unit takes them as given and verifies no proof by itself. Refuses
        with "merkle" any opened value not under its root, and with "shape"
        a proof whose region split, periodic count or query count is not the
        those of attestation statement.
"""

import v4_decode
import v4_merkle

# The evaluation domain of the attestation point is 2^23 (spec/attest PARAMS).
LOG_N: constant(uint256) = 23
FOLD_LOG: constant(uint256) = 3
GROUP: constant(uint256) = 128


@internal
@view
def _digest(at: uint256) -> bytes32:
    return convert(slice(msg.data, at, 32), bytes32)


@internal
@view
def _check(L: v4_decode.Layout, pos: DynArray[uint256, v4_merkle.MAX_Q], periodic_root: bytes32):
    assert L.region_width == v4_merkle.REGION_WIDTH, "shape"
    assert L.row_width == v4_merkle.TRACE_WIDTH, "shape"
    assert L.n_periodic == v4_merkle.N_PERIODIC, "shape"
    assert len(pos) == L.n_q and L.n_layers * FOLD_LOG < LOG_N, "shape"
    nq: uint256 = len(pos)

    for m: uint256 in range(L.n_layers, bound=v4_decode.MAX_LAYERS):
        depth: uint256 = LOG_N - FOLD_LOG * (m + 1)
        idx: DynArray[uint256, v4_merkle.MAX_Q] = []
        leaf: DynArray[bytes32, v4_merkle.MAX_Q] = []
        for k: uint256 in range(nq, bound=v4_merkle.MAX_Q):
            idx.append(pos[k] % (1 << depth))
            leaf.append(v4_merkle._leaf_fold(L.fri_queries + (k * L.n_layers + m) * GROUP))
        got: bytes32 = v4_merkle._root(depth, idx, leaf, L.stream_at[m], L.stream_len[m])
        assert got == self._digest(L.roots + 32 * m), "merkle"

    row: uint256 = 8 * L.row_width + 16
    region: DynArray[bytes32, v4_merkle.MAX_Q] = []
    perm: DynArray[bytes32, v4_merkle.MAX_Q] = []
    comp: DynArray[bytes32, v4_merkle.MAX_Q] = []
    per: DynArray[bytes32, v4_merkle.MAX_Q] = []
    for k: uint256 in range(nq, bound=v4_merkle.MAX_Q):
        at: uint256 = L.queries + k * row
        region.append(v4_merkle._leaf_region(at))
        perm.append(v4_merkle._leaf_perm(at + 8 * L.region_width))
        comp.append(v4_merkle._leaf_comp(at + 8 * L.row_width))
        per.append(v4_merkle._leaf_periodic(L.openings + k * 8 * L.n_periodic))

    s: uint256 = L.n_layers
    assert v4_merkle._root(LOG_N, pos, region, L.stream_at[s], L.stream_len[s]) == self._digest(L.trace_root), "merkle"
    assert v4_merkle._root(LOG_N, pos, perm, L.stream_at[s + 1], L.stream_len[s + 1]) == self._digest(L.perm_root), "merkle"
    assert v4_merkle._root(LOG_N, pos, comp, L.stream_at[s + 2], L.stream_len[s + 2]) == self._digest(L.comp_root), "merkle"
    assert v4_merkle._root(LOG_N, pos, per, L.stream_at[s + 3], L.stream_len[s + 3]) == periodic_root, "merkle"
