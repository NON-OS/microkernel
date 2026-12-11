# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title The public words the proof of a transfer is checked against
@notice The pool decodes the record into 66 Goldilocks words and hands them
        to the verifier with the proof. No circuit computes a hash to bind
        the record: every field is a public word, and the ciphertext enters
        as its keccak256 c, computed here. Order: chain id (1), pool (5),
        payee (5), the current root R_old (4), the membership root R_mem
        (4), the new root R' (4), the insert index n (1), nf0, nf1, cm0,
        cm1, cm2 (4 each), fee, tip, amount in, amount out (1 each), asset
        (5), counterparty (5), c (8). Field words are four 64-bit limbs, low
        first, each already checked below the modulus; addresses and c are
        32-bit limbs, low first. Every word is canonical; nothing is reduced.
"""

import shield_record as sr

PUB: constant(uint256) = 66


@internal
@view
def words(payee: address, r_old: bytes32, r_mem: bytes32, rec: bytes32[14], c: bytes32) -> uint256[PUB]:
    """The 66 public words, in the order above, filled in place: a helper
    taking the array would copy all of it at every call."""
    o: uint256[PUB] = empty(uint256[PUB])
    o[0] = chain.id
    me: uint256 = convert(self, uint256)
    pay: uint256 = convert(payee, uint256)
    asset: uint256 = convert(rec[sr.ASSET], uint256)
    who: uint256 = convert(rec[sr.COUNTERPARTY], uint256)
    for i: uint256 in range(5):
        o[1 + i] = (me >> (32 * i)) & (2**32 - 1)
        o[6 + i] = (pay >> (32 * i)) & (2**32 - 1)
        o[48 + i] = (asset >> (32 * i)) & (2**32 - 1)
        o[53 + i] = (who >> (32 * i)) & (2**32 - 1)
    old: uint256 = convert(r_old, uint256)
    mem: uint256 = convert(r_mem, uint256)
    new: uint256 = convert(rec[sr.NEW_ROOT], uint256)
    for i: uint256 in range(4):
        o[11 + i] = (old >> (64 * i)) & (2**64 - 1)
        o[15 + i] = (mem >> (64 * i)) & (2**64 - 1)
        o[19 + i] = (new >> (64 * i)) & (2**64 - 1)
    o[23] = convert(rec[sr.INSERT_INDEX], uint256)
    for j: uint256 in range(5):
        x: uint256 = convert(rec[sr.NF0 + j], uint256)
        for i: uint256 in range(4):
            o[24 + 4 * j + i] = (x >> (64 * i)) & (2**64 - 1)
    o[44] = convert(rec[sr.FEE], uint256)
    o[45] = convert(rec[sr.TIP], uint256)
    o[46] = convert(rec[sr.AMOUNT_IN], uint256)
    o[47] = convert(rec[sr.AMOUNT_OUT], uint256)
    h: uint256 = convert(c, uint256)
    for i: uint256 in range(8):
        o[58 + i] = (h >> (32 * i)) & (2**32 - 1)
    return o
