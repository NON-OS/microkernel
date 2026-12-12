#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The world of tools/devnet_flows.py: the local node, the deployed set,
the machines, the books checked after every flow, and the steps every
flow shares: registration on a quote, a jury drawn and judged, a credit
withdrawn.

Every call goes to the node devnet_flows.run() was given, a local anvil
node at 127.0.0.1, and nowhere else."""

import hashlib
import json
import os
import sys
import urllib.request

from cryptography.hazmat.primitives import hashes, serialization
from cryptography.hazmat.primitives.asymmetric import ec, x25519
from cryptography.hazmat.primitives.asymmetric.utils import Prehashed, decode_dss_signature
from eth_abi import encode
from eth_keys import keys
from eth_utils import keccak, to_checksum_address

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import block_header  # noqa: E402
import deploy_plan  # noqa: E402
import devnet as d  # noqa: E402
import devnet_tpm as dt  # noqa: E402
from devnet import BOND, CHAIN, E18, NOX, PAIR, TAG, calldata  # noqa: E402

ZERO = b"\x00" * 32
DAY = 86400
DEAD = "0x000000000000000000000000000000000000dEaD"
# Every jury fee: five winners leave 3 wei, which a contract burns or, on
# the settlement, sends to the dead address.
FEE, REST = 50 * E18 + 3, 3
SOFTWARE = 27
EPOCH = 7200
# The block hash history (EIP-2935) and beacon root (EIP-4788) contracts.
# Every block writes a slot of each, which a fork first reads from its
# endpoint, one request a block. No contract of the set calls either
# (BLOCKHASH is answered by the node itself), so both are emptied on this
# node and an epoch of empty blocks is mined in seconds.
SYSTEM = ("0x0000F90827F1C53a10cb7A02335B175320002935", "0x000F3df6D732807Ef1319fB7B8bB8522d0Beac02")
PANEL_T = ("(uint8,uint8,uint8,uint8,uint8,uint64,uint64,uint64,bytes32,uint256,"
           "bytes32[5],bytes32[5],uint256[5],bytes32[])")
DECISION_T = "(uint8,uint64,address,uint256,uint256,bytes32,address[])"
MACHINE_T = ["address", "uint32", "uint32", "uint8", "uint64", "address", "bytes32", "bytes32",
             "bytes32", "uint256", "uint256", "uint256"]
ACTIVE, EXITING, CLOSED, SLASHED = 1, 2, 3, 4
JURY_OPENED = keccak(b"JuryOpened(bytes32,uint8,bytes32,uint64)")
TRANSFER = keccak(b"Transfer(address,address,uint256)")
# Each ledger: the views whose sum the contract must hold in $NOX.
BOOKS = {"NoxWorkSettlement": ("held()", "total_credit()", "pooled()"),
         "NoxChunkEscrow": ("held()", "total_credit()", "pooled()"),
         "NoxJury": ("held()", "totalCredit()"),
         "NoxReleaseRegistry": ("held()", "totalCredit()"),
         "NoxProofBounty": ("held()", "totalCredit()"),
         "NoxTpmChallenge": ("held()", "totalCredit()")}


def person(label):
    return to_checksum_address(keccak(b"flows " + label.encode())[12:])


class Machine:
    """A machine: its operator key, its owner, its seal key, and either a
    TPM or a software attestation key."""

    def __init__(self, label, image, tpm=None, ek=None):
        self.label, self.image, self.tpm, self.mid = label, image, tpm, None
        seed = label.encode()
        self.op = keys.PrivateKey(keccak(b"flows operator " + seed))
        self.operator = self.op.public_key.to_checksum_address()
        self.owner = person("owner " + label)
        self.seal = x25519.X25519PrivateKey.from_private_bytes(keccak(b"flows seal " + seed))
        self.seal_pk = self.seal.public_key().public_bytes(serialization.Encoding.Raw,
                                                           serialization.PublicFormat.Raw)
        if tpm:
            self.x, self.y, self.ek = tpm.x, tpm.y, tpm.ek_hash
            return
        scalar = int.from_bytes(keccak(b"flows attestation key " + seed), "big") % (d.P256_N - 1) + 1
        self.ak = ec.derive_private_key(scalar, ec.SECP256R1())
        pub = self.ak.public_key().public_numbers()
        self.x, self.y = pub.x.to_bytes(32, "big"), pub.y.to_bytes(32, "big")
        self.ek = ek or keccak(b"flows endorsement key " + seed)

    def quote(self, extra):
        """The quote over `extra`: made by the TPM, or laid out and signed
        in software for a machine with none."""
        if self.tpm:
            return self.tpm.quote(extra)
        q = d.quote(extra, d.DIGEST)
        r, s = decode_dss_signature(self.ak.sign(
            hashlib.sha256(q).digest(), ec.ECDSA(Prehashed(hashes.SHA256()), deterministic_signing=True)))
        return q, r.to_bytes(32, "big"), s.to_bytes(32, "big")


class World:
    """The node, the deployed set, the machines and the books."""

    def __init__(self, node, at, rset, work):
        self.node, self.at, self.rset, self.work = node, at, rset, work
        self.by_id, self.funded, self.known, self.facts = {}, set(), {PAIR, DEAD, d.DEPLOYER, *at.values()}, {}
        self.supply, self.dead = self.supply_now(), self.balance(DEAD)
        self.start = None

    def send(self, sender, to, data, label):
        if sender not in self.funded:
            self.node("anvil_setBalance", sender, hex(10 * E18))
            self.funded.add(sender)
            self.known.add(sender)
        return self.node.send(sender, self.at.get(to, to), data, label)

    def read(self, to, sig, types=(), values=(), out=None):
        return self.node.call(self.at.get(to, to), sig, types, values, out)

    def one(self, to, sig, types=(), values=(), out="uint256"):
        return self.read(to, sig, types, values, [out])[0]

    def refused(self, sender, to, data):
        """The revert reason of a call the node refuses, or None."""
        body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "eth_call", "params": [
            {"from": sender, "to": self.at.get(to, to), "data": "0x" + data.hex()}, "latest"]})
        req = urllib.request.Request(self.node.url, body.encode(), {"Content-Type": "application/json"})
        with urllib.request.urlopen(req, timeout=120) as r:
            out = json.load(r)
        return out["error"]["message"] if "error" in out else None

    def block(self):
        return int(self.node("eth_blockNumber"), 16)

    def mine(self, n):
        """`n` empty blocks, 12 seconds apart."""
        self.node("evm_setNextBlockTimestamp", self.node.clock + d.BLOCK_S)
        self.node("anvil_mine", hex(n), hex(d.BLOCK_S))
        self.node.clock = int(self.node("eth_getBlockByNumber", "latest", False)["timestamp"], 16)

    def until(self, t):
        """The next block is at `t` or later."""
        self.node.clock = max(self.node.clock, t - d.BLOCK_S)

    def next_epoch(self):
        """Mines to the first block of the next epoch: draw weights and
        the audit seed are read there."""
        b = self.block()
        self.mine((b // EPOCH + 1) * EPOCH - b)

    def pay(self, who, amount):
        """$NOX from the pair, a real holder, impersonated on this node."""
        self.known.add(who)
        self.send(PAIR, NOX, calldata("transfer(address,uint256)", who, amount), "fund")

    def approve(self, who, spender, amount):
        self.send(who, NOX, calldata("approve(address,uint256)", self.at[spender], amount), "approve")

    def balance(self, who):
        return self.one(NOX, "balanceOf(address)", ["address"], [self.at.get(who, who)])

    def supply_now(self):
        return self.node.call(NOX, "totalSupply()", out=["uint256"])[0]

    def machine(self, mid):
        return self.read("NoxMachineBond", "machineOf(bytes32)", ["bytes32"], [mid], MACHINE_T)

    def burned(self):
        """What the set burned: every $NOX transfer to the zero address
        since the fork block, each of which must come from the set."""
        logs = self.node("eth_getLogs", {"address": NOX, "fromBlock": hex(d.FORK_BLOCK + 1),
                                         "toBlock": "latest",
                                         "topics": ["0x" + TRANSFER.hex(), None, "0x" + "00" * 32]})
        inside = {a.lower() for a in self.at.values()}
        for g in logs:
            if "0x" + g["topics"][1][26:] not in inside:
                raise SystemExit(f"a burn from outside the set: {g['topics'][1]}")
        return sum(int(g["data"], 16) for g in logs)

    def books(self, label):
        """The invariants, after the flow `label`."""
        if not self.one("NoxMachineBond", "solvent()", out="bool"):
            raise SystemExit(f"{label}: the bond is insolvent")
        for name, views in BOOKS.items():
            owed, held = sum(self.one(name, v) for v in views), self.balance(name)
            if held < owed or (name != "NoxWorkSettlement" and held != owed):
                raise SystemExit(f"{label}: {name} holds {held}, its ledger says {owed}")
        burned = self.burned()
        if self.supply - self.supply_now() != burned:
            raise SystemExit(f"{label}: supply fell {self.supply - self.supply_now()}, burned {burned}")
        total = sum(self.balance(a) for a in sorted(self.known))
        if self.start is None:
            self.start = total + burned
        if total + burned != self.start:
            raise SystemExit(f"{label}: {self.start - total - burned} wei of $NOX left the accounts of the run")
        self.facts[label + " burned"] = str(burned)
        print(f"books after {label}: bond solvent, six ledgers held, {burned} wei burned, supply conserved")


def deploy(node, tpm_image):
    """The plan of devnet.config() with the TPM image as a second genesis
    image, sent and checked as devnet.deploy() does."""
    node("anvil_setNonce", d.DEPLOYER, "0x0")
    cfg = d.config()
    for k in ("jury_fee", "registry_jury_fee", "bounty_jury_fee", "tpm_jury_fee"):
        cfg[k] = FEE
    cfg["genesis_images"].append({"pcr_select_hash": tpm_image[0].hex(), "pcr_digest": tpm_image[1].hex(),
                                  "capsule_measurements": [c.hex() for c in d.CAPSULES]})
    d.boa.fork(node.url, block_identifier="latest", allow_dirty=True, cache_dir=None)
    plan = deploy_plan.plan(cfg)
    for tx in plan["transactions"]:
        rc = node.send(d.DEPLOYER, None, bytes.fromhex(tx["data"][2:]), tx["contract"])
        if to_checksum_address(rc["contractAddress"]) != tx["address"]:
            raise SystemExit(f"{tx['contract']} landed at {rc['contractAddress']}, planned {tx['address']}")
    d.boa.fork(node.url, block_identifier="latest", allow_dirty=True, cache_dir=None)
    checks = deploy_plan.self_check(plan)
    return {tx["contract"]: tx["address"] for tx in plan["transactions"]}, len(checks)


def image_of(q):
    """The PCR selection hash and PCR digest of a quote."""
    return hashlib.sha256(d.selection(q)).digest(), q[-32:]


def image_id(image):
    return deploy_plan.release_id(image[0].hex(), image[1].hex())


def quoted(w, m, mid):
    """A quote of `m` answering the challenge of the bond for `mid` at the
    newest block: the reference block, the posture, the quote, r and s."""
    ref = w.block()
    ref_hash = bytes.fromhex(w.node("eth_getBlockByNumber", hex(ref), False)["hash"][2:])
    challenge = hashlib.sha256(encode(
        ["bytes32", "uint256", "address", "bytes32", "address", "uint64", "bytes32"],
        [TAG["quote"], CHAIN, w.at["NoxMachineBond"], mid, m.operator, ref, ref_hash])).digest()
    posture = (d.REGISTRY_ROOT, w.rset, 2, True, 0, 0)
    q, r, s = m.quote(d.bound(challenge, posture))
    return ref, posture, q, r, s


def registration(w, m, anchor=ZERO):
    """The register calldata of `m` under the id its key hash has now."""
    mid = w.one("NoxMachineBond", "machineIdOf(bytes32)", ["bytes32"], [m.ek], "bytes32")
    ref, posture, q, r, s = quoted(w, m, mid)
    reg = (m.ek, m.x, m.y, m.operator, m.owner, image_id(m.image), anchor, ref)
    return mid, calldata(f"register({d.REGISTRATION_T},{d.POSTURE_T},bytes,bytes32,bytes32,uint256)",
                         reg, posture, q, r, s, BOND)


def register(w, m):
    w.pay(m.operator, BOND)
    w.approve(m.operator, "NoxMachineBond", BOND)
    m.mid, data = registration(w, m)
    w.send(m.operator, "NoxMachineBond", data, "register " + m.label)
    w.send(m.operator, "NoxProofBounty", calldata("setSealKey(bytes32,bytes32)", m.mid, m.seal_pk), "seal key")
    w.by_id[m.mid] = m
    w.known.update((m.operator, m.owner))
    return m.mid


def warm(w, machines):
    w.until(w.node.clock + d.WARMUP + d.BLOCK_S)
    for m in machines:
        w.send(d.DEPLOYER, "NoxMachineBond", calldata("warm(bytes32)", m.mid), "warm")


def jury_of(rc):
    """The panel a transaction opened."""
    return bytes.fromhex([g for g in rc["logs"] if g["topics"][0] == "0x" + JURY_OPENED.hex()][0]["topics"][1][2:])


def panel(w, jid):
    p = w.read("NoxJury", "panelOf(bytes32)", ["bytes32"], [jid], [PANEL_T])[0]
    return {"state": p[2], "draw": p[5], "commit_end": p[6], "reveal_end": p[7], "jurors": list(p[10])}


def drawn(w, jid):
    """The panel once five jurors are seated: mined past its draw block and
    drawn with the header of that block as proof of its mix, again if the
    draw block moved."""
    keeper = person("keeper")
    for _ in range(4):
        p = panel(w, jid)
        if p["state"] != 1:
            break
        if p["draw"] > w.block():
            w.mine(p["draw"] - w.block())
        hd = block_header.fetch(w.node.url, p["draw"])
        w.send(keeper, "NoxJury", calldata("draw(bytes32,bytes)", jid, hd), "draw")
    p = panel(w, jid)
    if p["state"] != 2 or ZERO in p["jurors"]:
        raise SystemExit(f"panel {jid.hex()} not drawn: {p}")
    return p


def verdict(w, jid, p, vote_of):
    """Commit, reveal, resolve and, after the appeal window, finalize: each
    juror votes vote_of(machine, seat). The votes, by seat."""
    keeper, votes = person("keeper"), []
    for i, mid in enumerate(p["jurors"]):
        m, salt = w.by_id[mid], keccak(b"flows salt" + jid + mid)
        votes.append(vote_of(m, i))
        commit = keccak(encode(["bytes32", "bytes32", "uint256", "bytes32"], [jid, mid, votes[i], salt]))
        w.send(m.operator, "NoxJury", calldata("commitVote(bytes32,bytes32,bytes32)", jid, mid, commit), "commit")
    w.until(p["commit_end"])
    for i, mid in enumerate(p["jurors"]):
        w.send(w.by_id[mid].operator, "NoxJury",
               calldata("revealVote(bytes32,bytes32,uint256,bytes32)", jid, mid, votes[i],
                        keccak(b"flows salt" + jid + mid)), "reveal")
    w.send(keeper, "NoxJury", calldata("resolve(bytes32)", jid), "resolve")
    dec = w.read("NoxJury", "decisionOf(bytes32)", ["bytes32"], [jid], [DECISION_T])[0]
    w.until(dec[1])
    w.send(keeper, "NoxJury", calldata("finalize(bytes32)", jid), "finalize")
    return votes


def judged(w, jid, vote_of):
    return verdict(w, jid, drawn(w, jid), vote_of)


def withdrawn(w, who, name, sig="withdrawCredit(address)"):
    """`who` withdraws its credit on `name`: what arrived."""
    before = w.balance(who)
    w.send(who, name, calldata(sig, who), "withdraw")
    return w.balance(who) - before


def juror_paid(w, name):
    """One owner of a juror withdraws its share of the fees on `name`:
    what arrived, which is what the ledger credited."""
    for m in w.by_id.values():
        credit = w.one(name, "credit(address)", ["address"], [m.owner])
        if credit:
            got = withdrawn(w, m.owner, name)
            if got != credit or credit % (FEE // 5) != 0:
                raise SystemExit(f"{name}: a juror credited {credit} withdrew {got}")
            return got
    raise SystemExit(f"{name}: no juror was credited")


def tpm_jury(w, jid, target, shown, answer, root):
    """A TPM jury on `target`: every juror runs devnet_tpm.juror_vote on
    what the machine shows, with a secret of its own."""
    reasons = []

    def vote_of(m, i):
        held = tuple(w.machine(target)[6:8])
        vote, why = dt.juror_vote(
            w.work, root, shown,
            lambda h: w.one("NoxMachineBond", "machineIdOf(bytes32)", ["bytes32"], [h], "bytes32") == target,
            held, answer, keccak(b"flows secret" + jid + m.mid)[:16])
        reasons.append(why)
        return vote

    return judged(w, jid, vote_of), reasons


def challenge(w, who, mid):
    w.pay(who, FEE)
    w.approve(who, "NoxTpmChallenge", FEE)
    return jury_of(w.send(who, "NoxTpmChallenge", calldata("challenge(bytes32)", mid), "challenge"))
