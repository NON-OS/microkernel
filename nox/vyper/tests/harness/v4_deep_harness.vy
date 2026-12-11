# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@notice Test harness only: the header, the format-7 decoder, the transcript
        and the DEEP check at the parameters of the attestation statement, with
        the value of the composition at z given. Never deployed.
"""

import v4_header
import v4_decode
import v4_transcript
import v4_deep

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
def replay_attest(proof: Bytes[131072], words: DynArray[uint256, 64], comp_z: uint256[2]) -> bool:
    assert len(proof) >= 40, "length"
    L: v4_decode.Layout = self._layout(len(proof), slice(proof, 0, 40), words)
    c: v4_transcript.Challenges = v4_transcript._replay(L, words)
    return True


@external
@view
def deep_attest(proof: Bytes[131072], words: DynArray[uint256, 64], comp_z: uint256[2]) -> bool:
    assert len(proof) >= 40, "length"
    L: v4_decode.Layout = self._layout(len(proof), slice(proof, 0, 40), words)
    c: v4_transcript.Challenges = v4_transcript._replay(L, words)
    v4_deep._check(L, c, comp_z)
    return True
