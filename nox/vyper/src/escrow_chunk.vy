# pragma version 0.4.3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""
@title escrow_chunk
@notice The on-chain check of one disputed chunk, as userland/nonos_nox_chunks
        builds it. A package is cut into 1024-byte chunks, the last
        zero-padded. A leaf is keccak256(abi_encode(uint8 tree, uint64 i,
        bytes32 h)), tree 0 for the plain chunks and 1 for the cipher
        chunks; a tree hashes each pair sorted, an odd node rising
        unpaired. Word j of chunk the keystream of i is keccak256(abi_encode(K,
        uint64 i, uint32 j)), and a cipher chunk is the plain chunk XOR its
        keystream. A chunk is bad when its cipher leaf is under cipherRoot,
        the leaf of the claimed plain hash is under chunkRoot, and the cipher
        chunk decrypted under K does not hash to the claimed plain hash.
        Specification: Escrow.lean, Call.dispute (`valid`).
"""

CHUNK: constant(uint256) = 1024
WORDS: constant(uint256) = 32
# A proof of 40 levels covers 2**40 chunks, more than a uint64 content
# length of 1024-byte chunks can need beyond 2**54 bytes.
MAX_DEPTH: constant(uint256) = 40
PLAIN_TREE: constant(uint8) = 0
CIPHER_TREE: constant(uint8) = 1


@internal
@pure
def _leaf(tree: uint8, i: uint64, h: bytes32) -> bytes32:
    return keccak256(abi_encode(tree, i, h))


@internal
@pure
def _root(leaf: bytes32, proof: DynArray[bytes32, MAX_DEPTH]) -> bytes32:
    node: bytes32 = leaf
    for sib: bytes32 in proof:
        if convert(node, uint256) <= convert(sib, uint256):
            node = keccak256(concat(node, sib))
        else:
            node = keccak256(concat(sib, node))
    return node


@internal
@pure
def _plain_hash(key: bytes32, i: uint64, c: Bytes[CHUNK]) -> bytes32:
    # The 32 plain words, abi-encoded as a static array: exactly the 1024
    # plain bytes, hashed as the seller hashed them.
    words: uint256[WORDS] = empty(uint256[WORDS])
    for j: uint256 in range(WORDS):
        ks: bytes32 = keccak256(abi_encode(key, i, convert(j, uint32)))
        words[j] = extract32(c, j * 32, output_type=uint256) ^ convert(ks, uint256)
    return keccak256(abi_encode(words))


@internal
@pure
def _bad(chunk_root: bytes32, cipher_root: bytes32, content_len: uint64, key: bytes32,
         i: uint64, c: Bytes[CHUNK], plain_hash: bytes32,
         cipher_proof: DynArray[bytes32, MAX_DEPTH],
         leaf_proof: DynArray[bytes32, MAX_DEPTH]) -> bool:
    """True when chunk `i` is proven bad; reverts when the evidence is not
    the chunk of this order. i < ceil(content_len / CHUNK) is i * CHUNK <
    content_len."""
    assert len(c) == CHUNK, "not a chunk"
    assert convert(i, uint256) * CHUNK < convert(content_len, uint256), "no such chunk"
    assert self._root(self._leaf(CIPHER_TREE, i, keccak256(c)), cipher_proof) == cipher_root, \
        "not the cipher"
    assert self._root(self._leaf(PLAIN_TREE, i, plain_hash), leaf_proof) == chunk_root, \
        "not the listing"
    return self._plain_hash(key, i, c) != plain_hash
