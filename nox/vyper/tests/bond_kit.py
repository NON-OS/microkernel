# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Building NoxMachineBond for tests: the bond over a test token, a registry
stand-in and fixed settlement and jury addresses; machines registered with
real TPM quotes signed by P-256 attestation keys enrolled in a Merkle tree;
statements signed under the EIP-712 domain of the bond."""

import hashlib
import os
import struct

import blake3

import boa
from eth_abi import encode
from eth_hash.auto import keccak
from eth_keys import keys

import p256
from conftest import SRC, load
from test_bond_tpm import quote, selection

MIN_BOND, CAP_START, CAP_CEILING = 10**18, 10**22, 10**24
ANCHOR = b"\xa1" * 32
DIGEST = b"\x11" * 32
TAG = {k: keccak(f"NONOS.nox.{k}.v1".encode()) for k in ("machine", "enrol", "quote", "image")}
STATEMENT_T = ["bytes32", "uint8", "bytes32", "uint64", "bytes32", "bytes32", "uint32"]
TYPEHASH = keccak(b"Statement(bytes32 machineId,uint8 kind,bytes32 subject,uint64 seq,"
                  b"bytes32 body,bytes32 release,uint32 attestation)")


POSTURE = (b"\xb0" * 32, 2, True, 0, 0)


def bound(challenge, posture):
    """binding.rs qualifying_data: BLAKE3 over the context, the challenge,
    the registry root, the vendor and enforcing bytes, then the two counts
    big endian."""
    root, vendor, enforcing, grants, devices = posture
    return blake3.blake3(b"nonos.attest.bind.v3" + challenge + root
                         + bytes([vendor, int(enforcing)])
                         + struct.pack(">II", grants, devices)).digest()


def leaf(ek, x, y):
    return keccak(keccak(encode(["bytes32"] * 4, [TAG["enrol"], ek, x, y])))


def tree(leaves):
    """Levels of a sorted-pair Merkle tree, as OpenZeppelin MerkleProof
    folds it; the last level holds the root."""
    levels = [list(leaves)]
    while len(levels[-1]) > 1:
        lv, up = levels[-1], []
        for i in range(0, len(lv), 2):
            a, b = lv[i], lv[i + 1] if i + 1 < len(lv) else lv[i]
            up.append(keccak(min(a, b) + max(a, b)))
        levels.append(up)
    return levels


def proof(levels, i):
    out = []
    for lv in levels[:-1]:
        j = i ^ 1
        out.append(lv[j] if j < len(lv) else lv[i])
        i //= 2
    return out


def blockhash(n):
    """The hash the EVM gives for block n, one of the last 256."""
    return boa.env.evm.patch.prev_hashes[boa.env.evm.patch.block_number - n - 1]


def set_history():
    """Distinct non-zero hashes for the last 256 blocks."""
    boa.env.evm.patch.prev_hashes = [keccak(b"block%d" % i) for i in range(256)]


class Kit:
    def __init__(self, token, n=6, genesis=False):
        p256.install()
        set_history()
        if boa.env.evm.patch.block_number < 300:
            boa.env.time_travel(blocks=300)
        self.token = token
        self.reg = load("registry_stub.vy")
        self.settlement = boa.env.generate_address("settlement")
        self.jury = boa.env.generate_address("jury")
        self.treasury = boa.env.generate_address("treasury")
        self.keys = [p256.keypair(100 + i) for i in range(n)]
        self.eks = [keccak(b"ek%d" % i) for i in range(n)]
        self.levels = tree([leaf(e, x, y) for e, (_, x, y) in zip(self.eks, self.keys)])
        self.q = quote(b"\x00" * 32)
        self.release = keccak(encode(["bytes32"] * 3, [TAG["image"],
                              hashlib.sha256(selection(self.q)).digest(), DIGEST]))
        self.check = boa.load(os.path.join(SRC, "NoxQuoteCheck.vy"))
        self.b = boa.load(os.path.join(SRC, "NoxMachineBond.vy"), token.address, self.treasury,
                          self.settlement, self.jury, self.reg.address, self.check.address, [],
                          [self.levels[-1][0]], [self.release] if genesis else [], MIN_BOND,
                          CAP_START, CAP_CEILING)
        self.reg.set_live(ANCHOR, self.release, True)
        self.ops = [keys.PrivateKey(keccak(b"op%d" % i)) for i in range(n)]

    def mid(self, i):
        return keccak(encode(["bytes32", "bytes32"], [TAG["machine"], self.eks[i]]))

    def release_of(self, digest):
        """The image id of the test quote layout with PCR digest `digest`."""
        return keccak(encode(["bytes32"] * 3, [TAG["image"],
                      hashlib.sha256(selection(self.q)).digest(), digest]))

    def signed_quote(self, i, operator, ref, posture=POSTURE, digest=DIGEST):
        challenge = hashlib.sha256(encode(
            ["bytes32", "uint256", "address", "bytes32", "address", "uint64", "bytes32"],
            [TAG["quote"], boa.env.evm.patch.chain_id, self.b.address, self.mid(i), operator, ref,
             blockhash(ref)])).digest()
        q = quote(bound(challenge, posture), digest=digest)
        r, s = p256.sign(self.keys[i][0], hashlib.sha256(q).digest())
        return q, r, s

    def registration(self, i, operator, owner, ref, anchor=ANCHOR):
        _, x, y = self.keys[i]
        return (self.eks[i], x, y, operator, owner, self.release, anchor, ref)

    def register(self, i, amount=MIN_BOND, who=None, anchor=ANCHOR):
        op = self.ops[i].public_key.to_checksum_address()
        owner = who or op
        self.token.mint(owner, amount)
        with boa.env.prank(owner):
            self.token.approve(self.b.address, amount)
        ref = boa.env.evm.patch.block_number - 1
        q, r, s = self.signed_quote(i, op, ref)
        with boa.env.prank(owner):
            return self.b.register(self.registration(i, op, owner, ref, anchor), POSTURE, q, r, s,
                                   proof(self.levels, i), amount)

    def statement(self, i, kind=1, subject=b"\x05" * 32, seq=0, body=b"\x06" * 32,
                  release=None, attestation=0):
        st = (self.mid(i), kind, subject, seq, body, release or self.release, attestation)
        domain = keccak(encode(["bytes32", "bytes32", "bytes32", "uint256", "address"], [
            keccak(b"EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)"),
            keccak(b"NONOS Bond"), keccak(b"1"), boa.env.evm.patch.chain_id, self.b.address]))
        sh = keccak(encode(["bytes32"] + STATEMENT_T, [TYPEHASH] + list(st)))
        sig = self.ops[i].sign_msg_hash(keccak(b"\x19\x01" + domain + sh))
        return st, sig.to_bytes()[:64] + bytes([sig.v + 27])
