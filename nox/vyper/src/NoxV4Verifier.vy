# pragma version 0.4.3
# pragma optimize codesize
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title A verifier of nox_verify v4 attestation proofs
@notice Verifies a format-7 proof of the attestation statement of v4 (NON-OS/
        STARKs at a41bb8bb0dac) as `nox_verify::verify` does: the header and
        parameter identity, the public words, the decoding, the transcript
        and its grinds, the composition at z from the pinned program image,
        the DEEP check, and, through `NoxV4Openings` at an address fixed at
        deployment, the Merkle openings and the FRI folds; the code hash of that contract is pinned
        and checked at deployment. Reverts on any
        proof it refuses.
        The attestation point is 78 provable bits with the round errors
        summed (STARKs' soundness calculator), below the 100 the release
        requires of anything that releases funds (SC-7, SC-9). So
        `RELEASES_FUNDS`, which follows from `PROVABLE_BITS` and
        `FUNDS_THRESHOLD_BITS`, is False, and no NOX contract may move funds
        on its answer. No owner, no state, nothing to change.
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
# at 80, never does.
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
