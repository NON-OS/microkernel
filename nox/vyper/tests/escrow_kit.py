# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The world of NoxChunkEscrow in Python, derived independently of the contract
from userland/nonos_nox_chunks: 1024-byte chunks, the last zero-padded;
leaves keccak256(abi.encode(uint8 tree, uint64 i, bytes32 h)); trees of
sorted pairs with an odd node rising unpaired; keystream word j of chunk i
keccak256(abi.encode(K, uint64 i, uint32 j)); the order id, the refund
commitment and the CREATE2 deposit address. `deploy` puts the forwarder and
the escrow at addresses fixed in advance, each naming the other."""

import os

import boa
from eth_abi import encode
from eth_utils import keccak, to_checksum_address

from conftest import CAP_CEILING, CAP_START, SRC, nox_load
from market import next_address

CHUNK = 1024
DAY = 86400
MAX_DELIVERY = 7 * DAY
DISPUTE_WINDOW = 3 * DAY
ORDER_TAG = keccak(b"NONOS.nox.order.v1")
REFUND_TAG = keccak(b"NONOS.nox.refund.v1")
TERMS_T = ["bytes32", "bytes32", "bytes32", "address", "address", "uint256", "uint64",
           "uint64", "bytes32", "uint64", "bytes32", "bytes32", "bytes32", "bytes32"]
TERMS = "(" + ",".join(TERMS_T) + ")"
# The create_minimal_proxy_to initcode of Vyper around the implementation.
CLONE_HEAD = bytes.fromhex("602d3d8160093d39f3363d3d373d3d3d363d73")
CLONE_TAIL = bytes.fromhex("5af43d82803e903d91602b57fd5bf3")
EIP1167_RUNTIME = (bytes.fromhex("363d3d373d3d3d363d73"), bytes.fromhex("5af43d82803e903d91602b57fd5bf3"))


def leaf(tree, i, h):
    return keccak(encode(["uint8", "uint64", "bytes32"], [tree, i, h]))


def pair(a, b):
    lo, hi = sorted([a, b])
    return keccak(lo + hi)


def up(level):
    return [pair(level[k], level[k + 1]) if k + 1 < len(level) else level[k]
            for k in range(0, len(level), 2)]


def root(leaves):
    level = list(leaves)
    while len(level) > 1:
        level = up(level)
    return level[0]


def proof(leaves, i):
    level, out = list(leaves), []
    while len(level) > 1:
        if (i ^ 1) < len(level):
            out.append(level[i ^ 1])
        level, i = up(level), i // 2
    return out


def chunks(content):
    return [content[k:k + CHUNK].ljust(CHUNK, b"\x00") for k in range(0, len(content), CHUNK)]


def keystream(key, i, j):
    return keccak(encode(["bytes32", "uint64", "uint32"], [key, i, j]))


def xor_chunk(key, i, chunk):
    ks = b"".join(keystream(key, i, j) for j in range(CHUNK // 32))
    return bytes(a ^ b for a, b in zip(chunk, ks))


class Package:
    """A package, its chunk tree, and the cipher of one buyer under `key`."""

    def __init__(self, content, key):
        self.content, self.key = content, key
        self.plain = chunks(content)
        self.hashes = [keccak(c) for c in self.plain]
        self.cipher = [xor_chunk(key, i, c) for i, c in enumerate(self.plain)]
        self.plain_leaves = [leaf(0, i, h) for i, h in enumerate(self.hashes)]
        self.cipher_leaves = [leaf(1, i, keccak(c)) for i, c in enumerate(self.cipher)]
        self.chunk_root = root(self.plain_leaves)
        self.cipher_root = root(self.cipher_leaves)
        self.key_commit = keccak(key)

    def dispute(self, i):
        """dispute() arguments after the terms, for chunk i."""
        return (i, self.cipher[i], self.hashes[i], proof(self.cipher_leaves, i),
                proof(self.plain_leaves, i))


def refund_commit(to, salt):
    return keccak(encode(["bytes32", "address", "bytes32"], [REFUND_TAG, to, salt]))


def terms(pkg, payee, token, amount, deadline, refund_to, refund_salt=b"\x05" * 32,
          salt=b"\x07" * 32, window=DISPUTE_WINDOW, content_len=None):
    return (keccak(b"listing"), keccak(b"release"), keccak(b"bond"), str(payee), str(token),
            amount, deadline, window, pkg.chunk_root,
            len(pkg.content) if content_len is None else content_len, pkg.cipher_root,
            pkg.key_commit, refund_commit(str(refund_to), refund_salt), salt)


def order_id(escrow, t):
    return keccak(encode(["bytes32", "uint256", "address", TERMS],
                         [ORDER_TAG, boa.env.evm.patch.chain_id, str(escrow), t]))


def initcode_hash(forwarder):
    return keccak(CLONE_HEAD + bytes.fromhex(str(forwarder)[2:]) + CLONE_TAIL)


def deposit_address(escrow, oid, forwarder):
    pre = b"\xff" + bytes.fromhex(str(escrow)[2:]) + oid + initcode_hash(forwarder)
    return to_checksum_address(keccak(pre)[12:])


def deploy(token, team, cap_start=CAP_START, cap_ceiling=CAP_CEILING):
    """The forwarder, then the escrow at the address it names."""
    eoa = str(boa.env.eoa)
    at = next_address(eoa, 1)
    fwd = nox_load(os.path.join(SRC, "NoxDepositForwarder.vy"), at)
    e = nox_load(os.path.join(SRC, "NoxChunkEscrow.vy"), token.address, fwd.address, team,
                 cap_start, cap_ceiling)
    assert e.address == at
    return e, fwd


def now():
    return boa.env.evm.patch.timestamp
