# pragma version 0.4.3
# pragma optimize codesize
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title A verifier of nox_verify v4 attestation proofs
@notice Verifies a format-7 proof of the attestation statement of v4 as
        `nox_verify::verify` does (NON-OS/STARKs at a41bb8bb0dac): header,
        public words, decoding, transcript and grinds, the composition at z
        from the pinned program image and the DEEP check here; the Merkle
        openings and FRI folds in `NoxV4Openings`, whose code hash is checked
        at deployment. The point is 78 provable bits with the round errors
        summed, below the 100 required of anything that releases funds
        (SC-7, SC-9), so `RELEASES_FUNDS` is False and no NOX contract may
        move funds on its answer. No owner, no state, nothing to change.
"""

import v4_header
import v4_decode
import v4_transcript
import v4_program
import v4_compose
import v4_deep
from . import INoxV4Openings

# The provable soundness of the attestation point this verifier checks
# (nox_verify v4 PARAMS.md section 3; docs/security/kernel-profile-v2.md),
# and the least at which any answer may move funds (SC-7). Funds follow from
# the two, not from a switch anyone holds: a verifier of a point at 100
# provable bits or more releases funds from its deployment, and this one,
# at 78, never does.
PROVABLE_BITS: public(constant(uint256)) = 78
FUNDS_THRESHOLD_BITS: public(constant(uint256)) = 100
RELEASES_FUNDS: public(constant(bool)) = PROVABLE_BITS >= FUNDS_THRESHOLD_BITS
ATTEST_PARAMS: constant(bytes32) = 0xca819110ed337eeeb9dfa3282d9c0a6c37e5e6eabb45170c2158be0c12117f89
# keccak256 of NoxV4Openings' runtime code under the pinned compiler
# (compiler.lock); `tests/test_v4_verifier.py` recompiles it and compares.
OPENINGS_CODEHASH: constant(bytes32) = 0x2c80f446f4271d7680f80371e21b890544fed8e16d06615781b5a0342020e89c

openings: public(immutable(INoxV4Openings))


@deploy
def __init__(openings_: address):
    # The verifier trusts the openings the answer of the half, so it takes only the
    # contract whose code is NoxV4Openings, byte for byte.
    assert openings_.codehash == OPENINGS_CODEHASH, "openings"
    openings = INoxV4Openings(openings_)


@external
@view
def verify(proof: Bytes[131072], words: DynArray[uint256, 64], program: Bytes[4096]) -> bool:
    """
    @notice True for a proof v4 accepts under these nine public words, with
            `program` the attestation image v4 pins; a revert otherwise.
    @param proof The format-7 proof bytes.
    @param words The nine public words.
    @param program The attestation program image.
    @return True; it never returns False.
    @dev Reverts if the proof is shorter than 40 bytes or the image is not
         3,780 bytes ("length"), on a header the statement does not accept
         ("header"), wrong or non-canonical public words ("publics"), a
         malformed encoding ("encoding"), counts other than the statement
         ("shape"), a missed grind ("grind"), an image other than the pinned
         one ("program"), a zero denominator ("compose"), a failed DEEP check
         ("deep"), or if `NoxV4Openings` refuses the openings or folds.
    """
    assert len(proof) >= 40 and len(program) == v4_program.IMAGE_LEN, "length"
    v4_header._check(slice(proof, 0, 40), len(proof), ATTEST_PARAMS, words, 9)
    # The bytes of the proof start after the selector, its head word and its
    # length; the image after its own head word, the third, at byte 68.
    base: uint256 = 4 + convert(slice(msg.data, 4, 32), uint256) + 32
    L: v4_decode.Layout = v4_decode._decode(base, len(proof), 33, 8, True)
    c: v4_transcript.Challenges = v4_transcript._replay(L, words)
    img: uint256 = 4 + convert(slice(msg.data, 68, 32), uint256) + 32
    v4_deep._check(L, c, v4_compose._compose(img, L, c, words))
    assert staticcall openings.check(proof, L, base, c.folds, c.positions), "openings"
    return True
