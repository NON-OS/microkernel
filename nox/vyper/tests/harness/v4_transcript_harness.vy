# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test harness only: the header, the format-7 decoder and the
        transcript at the parameters of the attestation statement. Never deployed.
"""

import v4_header
import v4_decode
import v4_transcript

ATTEST_PARAMS: constant(bytes32) = 0xca819110ed337eeeb9dfa3282d9c0a6c37e5e6eabb45170c2158be0c12117f89


@internal
@view
def _layout(proof_len: uint256, header: Bytes[40], words: DynArray[uint256, 64]) -> v4_decode.Layout:
    v4_header._check(header, proof_len, ATTEST_PARAMS, words, 9)
    # The bytes of the proof start after the selector, its head word and its length.
    base: uint256 = 4 + convert(slice(msg.data, 4, 32), uint256) + 32
    return v4_decode._decode(base, proof_len, 33, 8, True)


@external
@view
def decode_attest(proof: Bytes[131072], words: DynArray[uint256, 64]) -> bool:
    assert len(proof) >= 40, "length"
    L: v4_decode.Layout = self._layout(len(proof), slice(proof, 0, 40), words)
    return True


@external
@view
def replay_attest(proof: Bytes[131072], words: DynArray[uint256, 64]) -> v4_transcript.Challenges:
    assert len(proof) >= 40, "length"
    L: v4_decode.Layout = self._layout(len(proof), slice(proof, 0, 40), words)
    return v4_transcript._replay(L, words)


@external
@view
def replay_with_count(proof: Bytes[131072], words: DynArray[uint256, 64], field: String[10],
                      count: uint256) -> v4_transcript.Challenges:
    # One count of the decoded layout set to `count`, so the shape check
    # meets it alone: a proof that encodes another count fails decoding first.
    assert len(proof) >= 40, "length"
    L: v4_decode.Layout = self._layout(len(proof), slice(proof, 0, 40), words)
    if field == "n_ood":
        L.n_ood = count
    elif field == "n_periodic":
        L.n_periodic = count
    elif field == "n_layers":
        L.n_layers = count
    elif field == "n_final":
        L.n_final = count
    else:
        assert field == "n_q", "field"
        L.n_q = count
    return v4_transcript._replay(L, words)
