# pragma version 0.4.3
# pragma optimize codesize
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The openings half of the nox_verify v4 attestation verifier
@notice Every value an attestation proof opens is under its committed root
        (`v4_trees`), and the radix-8 folds reach the final polynomial
        (`v4_fri`), for a proof `NoxV4Verifier` has already decoded and
        replayed. It takes the layout of that verifier, rebased to where the
        proof lies in this call, with its fold challenges and positions.
        It holds no state, has no owner and releases nothing; on its own its
        answer means only that these checks hold for the inputs given.
"""

import v4_decode
import v4_merkle
import v4_trees
import v4_fri
import v4_transcript

PERIODIC_ROOT: constant(bytes32) = 0xaeb47d73baf1404fa29b4b5d0a9f31e659465ae90717ae141679c77a000a55fb


@external
@view
def check(proof: Bytes[131072], L: v4_decode.Layout, old_base: uint256,
          folds: uint256[2][v4_transcript.N_LAYERS], positions: uint256[v4_transcript.N_Q]) -> bool:
    """
    @notice Checks every opened value of `proof` against its committed root
            and the radix-8 folds against the final polynomial.
    @param proof The format-7 proof bytes.
    @param L the layout of the proof as decoded by the caller, with offsets into
             the calldata of the caller.
    @param old_base The offset of the bytes of the proof in the calldata of the caller.
    @param folds The fold challenge of each FRI layer.
    @param positions The query positions.
    @return True; it never returns False.
    @dev Reverts with "shape" if the region width, row width, periodic count
         or query count is not that of the attestation statement, with "merkle" if
         an opened value is not under its root, and with "fri" if the layer
         count or final size differs or a fold does not match.
    """
    # The bytes of the proof start after the selector, its head word and its length.
    base: uint256 = 4 + convert(slice(msg.data, 4, 32), uint256) + 32
    R: v4_decode.Layout = v4_decode._rebase(L, old_base, base)
    pos: DynArray[uint256, v4_merkle.MAX_Q] = []
    for k: uint256 in range(v4_transcript.N_Q):
        pos.append(positions[k])
    v4_trees._check(R, pos, PERIODIC_ROOT)
    v4_fri._check(R, folds, positions)
    return True
