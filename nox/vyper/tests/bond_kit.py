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
from conftest import SRC, load, nox_load
from test_bond_tpm import quote, selection

MIN_BOND, CAP_START, CAP_CEILING = 10**18, 10**22, 10**24
ANCHOR = b"\xa1" * 32
DIGEST = b"\x11" * 32
TAG = {k: keccak(f"NONOS.nox.{k}.v1".encode()) for k in ("machine", "enrol", "quote", "image")}
STATEMENT_T = ["bytes32", "uint8", "bytes32", "uint64", "bytes32", "bytes32", "uint32"]
TYPEHASH = keccak(b"Statement(bytes32 machineId,uint8 kind,bytes32 subject,uint64 seq,"
                  b"bytes32 body,bytes32 release,uint32 attestation)")


def release_set(measurements):
    """release_set.rs: BLAKE3 over the domain, the count of distinct
    measurements (u32 BE), then each distinct measurement once, ascending."""
    distinct = sorted(set(measurements))
    return blake3.blake3(b"nonos.attest.release-set.v1" + struct.pack(">I", len(distinct))
                         + b"".join(distinct)).digest()


CAPSULES = [b"\x51" * 32, b"\x52" * 32]
RELEASE_SET = release_set(CAPSULES)
POSTURE = (b"\xb0" * 32, RELEASE_SET, 2, True, 0, 0)
RELEASE_TAG = keccak(b"NONOS.nox.release.v1")


def release_id(image, rset):
    return keccak(encode(["bytes32"] * 3, [RELEASE_TAG, image, rset]))


def bound(challenge, posture):
    """binding.rs qualifying_data (nonos.attest.bind.v4): BLAKE3 over the
    context, the challenge, the registry root, the release set, the vendor
    and enforcing bytes, then the two counts big endian."""
    root, rset, vendor, enforcing, grants, devices = posture
    return blake3.blake3(b"nonos.attest.bind.v4" + challenge + root + rset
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


ZERO_ADDRESS = "0x" + "00" * 20


def challenge(chain_id, bond, mid, operator, ref, ref_hash):
    """The extraData the bond expects in a quote (bond_admit.vy _challenge)."""
    return hashlib.sha256(encode(
        ["bytes32", "uint256", "address", "bytes32", "address", "uint64", "bytes32"],
        [TAG["quote"], chain_id, bond, mid, operator, ref, ref_hash])).digest()


class Kit:
    def __init__(self, token, n=6, genesis=False, tpm_challenge=None, cap=(CAP_START, CAP_CEILING)):
        p256.install()
        set_history()
        if boa.env.evm.patch.block_number < 300:
            boa.env.time_travel(blocks=300)
        self.token = token
        self.reg = load("registry_stub.vy")
        self.settlement = boa.env.generate_address("settlement")
        self.jury = boa.env.generate_address("jury")
        # An address outside the set, to receive slash and forfeit shares.
        self.outside = boa.env.generate_address("outside")
        self.keys = [p256.keypair(100 + i) for i in range(n)]
        self.eks = [keccak(b"ek%d" % i) for i in range(n)]
        self.q = quote(b"\x00" * 32)
        self.image = self.image_of(DIGEST)
        self.release = release_id(self.image, RELEASE_SET)
        self.check = nox_load(os.path.join(SRC, "NoxQuoteCheck.vy"))
        self.b = nox_load(os.path.join(SRC, "NoxMachineBond.vy"), token.address,
                          self.settlement, self.jury, self.reg.address, self.check.address, [],
                          [self.release] if genesis else [], MIN_BOND,
                          *cap, tpm_challenge or ZERO_ADDRESS)
        self.reg.set_live(ANCHOR, self.release, True)
        self.ops = [keys.PrivateKey(keccak(b"op%d" % i)) for i in range(n)]

    def mid(self, i):
        """The id key i registers under now (review B10)."""
        return self.b.machineIdOf(self.eks[i])

    def image_of(self, digest):
        """The image id of the test quote layout with PCR digest `digest`."""
        return keccak(encode(["bytes32"] * 3, [TAG["image"],
                      hashlib.sha256(selection(quote(b"\x00" * 32))).digest(), digest]))

    def release_of(self, digest, rset=RELEASE_SET):
        """The release that image runs with capsule set `rset`."""
        return release_id(self.image_of(digest), rset)

    def signed_quote(self, i, operator, ref, posture=POSTURE, digest=DIGEST):
        nonce = challenge(boa.env.evm.patch.chain_id, self.b.address, self.mid(i), operator, ref,
                          blockhash(ref))
        q = quote(bound(nonce, posture), digest=digest)
        r, s = p256.sign(self.keys[i][0], hashlib.sha256(q).digest())
        return q, r, s

    def registration(self, i, operator, owner, ref, anchor=ANCHOR):
        _, x, y = self.keys[i]
        return (self.eks[i], x, y, operator, owner, self.image, anchor, ref)

    def register(self, i, amount=MIN_BOND, who=None, anchor=ANCHOR):
        op = self.ops[i].public_key.to_checksum_address()
        owner = who or op
        # The operator sends the registration and pays the bond; the owner
        # takes the rights.
        self.token.mint(op, amount)
        with boa.env.prank(op):
            self.token.approve(self.b.address, amount)
        ref = boa.env.evm.patch.block_number - 1
        q, r, s = self.signed_quote(i, op, ref)
        with boa.env.prank(op):
            return self.b.register(self.registration(i, op, owner, ref, anchor), POSTURE, q, r, s,
                                   amount)

    def statement(self, i, kind=1, subject=b"\x05" * 32, seq=0, body=b"\x06" * 32,
                  release=None, attestation=0):
        st = (self.mid(i), kind, subject, seq, body, release or self.release, attestation)
        domain = keccak(encode(["bytes32", "bytes32", "bytes32", "uint256", "address"], [
            keccak(b"EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)"),
            keccak(b"NONOS Bond"), keccak(b"1"), boa.env.evm.patch.chain_id, self.b.address]))
        sh = keccak(encode(["bytes32"] + STATEMENT_T, [TYPEHASH] + list(st)))
        sig = self.ops[i].sign_msg_hash(keccak(b"\x19\x01" + domain + sh))
        return st, sig.to_bytes()[:64] + bytes([sig.v + 27])


def draw_count(b):
    """The jury count (jury_state._draw_count) from the words the bond
    stores, for tests of the bond without a jury (review J2)."""
    cw, gw, dw = b.drawCounts()
    tag = boa.env.evm.patch.block_number // 7200 + 1
    mask = 2**112 - 1

    def start(w):
        return (w >> 112) & mask if w >> 224 >= tag else w & mask
    a, g = start(cw), start(gw)
    dn, dg = (dw & mask, (dw >> 112) & mask) if dw >> 224 >= tag else (0, 0)
    n = max(a - g - dn, 0)
    if boa.env.evm.patch.timestamp < b.genesis() + 180 * 86400:
        n += max(g - dg, 0)
    return n


def drawn_raw(b, mid):
    """The word the Vyper bond stores for `mid` in bond_state.drawn: twice
    the draw weight plus the genesis class bit (review J2). Read from
    storage at keccak256(slot, key), the slot taken from the compiled
    layout, as the bond exports no getter and eval would compile code on
    every read."""
    slot = b.compiler_data.storage_layout["storage_layout"]["bond_state"]["drawn"]["slot"]
    return boa.env.get_storage(b.address, int.from_bytes(
        keccak(slot.to_bytes(32, "big") + bytes(mid)), "big"))


def drawn(b, mid):
    """The draw weight the Vyper bond holds for `mid` now."""
    return drawn_raw(b, mid) >> 1
