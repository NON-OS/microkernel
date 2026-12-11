# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title v4_header
@notice The first checks of a `nox_verify` v4 proof, in its order and with its
        refusals (NON-OS/STARKs at a41bb8bb0dac, nox_verify/src/lib.rs):
        "length" for a proof shorter than its 40-byte header or longer than
        128 KiB; "header" for anything but magic NOXP, format 7, protocol 1
        and a parameter id the statement accepts; "publics" for the wrong
        count of public words or a word not below p. It verifies no proof
        by itself: the rounds after the header are checked by the modules
        that follow, and until they all exist this verifier releases nothing.

        It takes the 40 bytes of the header and the length of the proof, not the
        proof: an external caller slices them from its calldata argument, so
        the proof is never copied into memory (copying a 115 KB proof cost
        385,011 gas). Every later unit reads the proof the same way.
"""

MAX_PROOF_BYTES: constant(uint256) = 131072
HEADER_BYTES: constant(uint256) = 40
MAX_WORDS: constant(uint256) = 64
MAGIC: constant(bytes4) = 0x4E4F5850
FORMAT_7: constant(uint256) = 7
PROTOCOL: constant(uint256) = 1
P: constant(uint256) = 18446744069414584321


@internal
@pure
def _u16le(b: Bytes[HEADER_BYTES], at: uint256) -> uint256:
    lo: uint256 = convert(slice(b, at, 1), uint256)
    hi: uint256 = convert(slice(b, at + 1, 1), uint256)
    return lo | (hi << 8)


@internal
@pure
def _check(header: Bytes[HEADER_BYTES], proof_len: uint256, accepted: bytes32,
           words: DynArray[uint256, MAX_WORDS], n_words: uint256) -> bytes32:
    """
    @notice Pass the header and the public words, or revert with the
            refusal nox_verify names first. `header` is the first 40 of the proof
            bytes and `proof_len` its length. Returns the parameter id.
    """
    assert proof_len >= HEADER_BYTES and proof_len <= MAX_PROOF_BYTES, "length"
    assert len(header) == HEADER_BYTES, "length"
    assert convert(slice(header, 0, 4), bytes4) == MAGIC, "header"
    assert self._u16le(header, 4) == FORMAT_7, "header"
    assert self._u16le(header, 6) == PROTOCOL, "header"
    params: bytes32 = extract32(header, 8)
    assert params == accepted, "header"
    assert len(words) == n_words, "publics"
    for w: uint256 in words:
        assert w < P, "publics"
    return params
