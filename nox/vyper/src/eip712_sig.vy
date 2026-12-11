# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title eip712_sig
@notice EIP-712 typed-data signatures under the domain the NOX meter signs
        with: name "NONOS Settlement", version "1", this chain and this
        contract. A signature is 65 bytes (r, s, v); a high s or a v other
        than 27 or 28 is refused, as the ECDSA of OpenZeppelin refuses them, so
        no signature has a second valid form.
"""

DOMAIN_TYPEHASH: constant(bytes32) = keccak256(
    "EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)"
)
NAME: constant(String[16]) = "NONOS Settlement"
VERSION: constant(String[1]) = "1"
NAME_HASH: constant(bytes32) = keccak256(NAME)
VERSION_HASH: constant(bytes32) = keccak256(VERSION)
# secp256k1 order / 2: the largest s accepted.
HALF_N: constant(uint256) = 57896044618658097711785492504343953926418782139537452191302581570759080747168


@internal
@view
def domain_separator() -> bytes32:
    # Computed per call, so a fork that changes chain.id changes the domain.
    return keccak256(abi_encode(DOMAIN_TYPEHASH, NAME_HASH, VERSION_HASH, chain.id, self))


@internal
@view
def recover(struct_hash: bytes32, sig: Bytes[65]) -> address:
    """The signer of a typed-data struct hash, or the zero address."""
    if len(sig) != 65:
        return empty(address)
    r: uint256 = extract32(sig, 0, output_type=uint256)
    s: uint256 = extract32(sig, 32, output_type=uint256)
    v: uint256 = convert(slice(sig, 64, 1), uint256)
    if s > HALF_N or (v != 27 and v != 28):
        return empty(address)
    digest: bytes32 = keccak256(concat(b"\x19\x01", self.domain_separator(), struct_hash))
    return ecrecover(digest, v, r, s)
