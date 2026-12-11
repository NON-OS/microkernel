# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title A shielded transfer record and its checks
@notice A transfer is a fixed 1,826-byte record: fourteen 32-byte words, then
        1,378 bytes of note ciphertext (docs/security/private-transfers.md).
        Words: the insert index n (the pool count it inserts at), the index
        of the root its memberships use, the new root R' its insert yields,
        two nullifiers, three commitments, fee, tip, asset, amount in,
        amount out and counterparty. Values are in units of 10**9 base
        units, each below 2**62; a record moves value in (a deposit from its
        counterparty) or out (a payout to it), never both. Roots, nullifiers
        and commitments are Goldilocks words: four 64-bit limbs, each below
        the modulus, so no value has two encodings.
"""

WORDS: constant(uint256) = 14
NOTES: constant(uint256) = 1378
RECORD: constant(uint256) = 1826
VALUE_LIMIT: constant(uint256) = 2**62
UNIT: constant(uint256) = 10**9
P: constant(uint256) = 18446744069414584321

INSERT_INDEX: constant(uint256) = 0
ROOT_INDEX: constant(uint256) = 1
NEW_ROOT: constant(uint256) = 2
NF0: constant(uint256) = 3
NF1: constant(uint256) = 4
CM0: constant(uint256) = 5
CM1: constant(uint256) = 6
CM2: constant(uint256) = 7
FEE: constant(uint256) = 8
TIP: constant(uint256) = 9
ASSET: constant(uint256) = 10
AMOUNT_IN: constant(uint256) = 11
AMOUNT_OUT: constant(uint256) = 12
COUNTERPARTY: constant(uint256) = 13
CIPHER: constant(uint256) = 448


@internal
@pure
def value_ok(v: bytes32) -> uint256:
    """A fee, tip or amount, refused at or above 2**62 units."""
    x: uint256 = convert(v, uint256)
    assert x < VALUE_LIMIT, "value range"
    return x


@internal
@pure
def index_ok(v: bytes32) -> uint256:
    """An index into the note sequence: below 2**30, the capacity of the tree."""
    x: uint256 = convert(v, uint256)
    assert x < 2**30, "index range"
    return x


@internal
@pure
def field_ok(w: bytes32):
    """A Goldilocks word: four 64-bit limbs, each below the modulus."""
    x: uint256 = convert(w, uint256)
    for i: uint256 in range(4):
        assert (x >> (64 * i)) & (2**64 - 1) < P, "field word"


@internal
@pure
def address_ok(w: bytes32) -> address:
    """An address word, refused unless its top 12 bytes are zero."""
    assert convert(w, uint256) < 2**160, "address word"
    return convert(convert(w, uint256), address)


@internal
@pure
def one_way(amount_in: uint256, amount_out: uint256):
    """A record deposits or pays out, never both."""
    assert amount_in == 0 or amount_out == 0, "both ways"
