# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title Shielded transfer records and the batch digest
@notice A transfer is a fixed 1,762-byte record: twelve 32-byte words, then
        1,378 bytes of note ciphertext. Its digest is keccak256 of the
        record; the digest D of a batch binds the chained record digests, the
        chain, the pool, the ERC-4337 gas words and the payee. The final
        the only public input of the proof is D (docs/security/private-transfers.md).
        Values are in units of 10**9 base units, each below 2**62. A record
        moves value in (a deposit from its counterparty) or out (a payout to
        it), never both.
"""

WORDS: constant(uint256) = 12
NOTES: constant(uint256) = 1378
RECORD: constant(uint256) = 1762
NMAX: constant(uint256) = 32
VALUE_LIMIT: constant(uint256) = 2**62
UNIT: constant(uint256) = 10**9

ROOT: constant(uint256) = 0
NF0: constant(uint256) = 32
NF1: constant(uint256) = 64
CM0: constant(uint256) = 96
CM1: constant(uint256) = 128
CM2: constant(uint256) = 160
FEE: constant(uint256) = 192
TIP: constant(uint256) = 224
ASSET: constant(uint256) = 256
AMOUNT_IN: constant(uint256) = 288
AMOUNT_OUT: constant(uint256) = 320
COUNTERPARTY: constant(uint256) = 352
CIPHER: constant(uint256) = 384


@internal
@pure
def count(size: uint256) -> uint256:
    """Records in a packed run of `size` bytes; refuses a partial or empty run."""
    n: uint256 = size // RECORD
    assert n > 0 and n <= NMAX and n * RECORD == size, "record shape"
    return n


@internal
@pure
def value_ok(v: uint256) -> uint256:
    """A fee, tip or amount, refused at or above 2**62 units."""
    assert v < VALUE_LIMIT, "value range"
    return v


@internal
@pure
def field_ok(w: bytes32):
    """A root, nullifier or commitment: four 64-bit limbs, each a canonical
    Goldilocks element (below 2**64 - 2**32 + 1), so no value has two
    encodings."""
    x: uint256 = convert(w, uint256)
    for i: uint256 in range(4):
        assert (x >> (64 * i)) & (2**64 - 1) < 18446744069414584321, "field word"


@internal
@pure
def one_way(amount_in: uint256, amount_out: uint256):
    """A record deposits or pays out, never both."""
    assert amount_in == 0 or amount_out == 0, "both ways"


@internal
@pure
def address_ok(w: bytes32) -> address:
    """An address word, refused unless its top 12 bytes are zero."""
    assert convert(w, uint256) < 2**160, "address word"
    return convert(convert(w, uint256), address)


@internal
@pure
def link(h: bytes32, d: bytes32) -> bytes32:
    """One step of the chain over record digests: h_i = keccak256(h_{i-1} || d_i)."""
    return keccak256(concat(h, d))


@internal
@view
def batch(h: bytes32, gasbind: bytes32, payee: address) -> bytes32:
    """D = keccak256(abi.encode(chain id, this contract, h_N, gasbind, payee))."""
    return keccak256(abi_encode(chain.id, self, h, gasbind, payee))


@internal
@pure
def gasbind(account_gas_limits: bytes32, pre_verification_gas: uint256, gas_fees: bytes32) -> bytes32:
    """The ERC-4337 gas words a batch binds; zero on the direct path."""
    return keccak256(abi_encode(account_gas_limits, pre_verification_gas, gas_fees))
