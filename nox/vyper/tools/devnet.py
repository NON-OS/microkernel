#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The local devnet of the Vyper set, and the userland fixtures recorded on it.

Every transaction goes to one anvil node on this host, run as chain
31337 and started fresh at block 26,578,595 of Ethereum mainnet. A plain
node, whose genesis is that block at its time, is the one a development
image is booted against: it computes the state root of every block, so
nox_settle proves storage against it. A fork, which writes a zero state
root, still serves the tests that only send transactions:

  anvil --port 8545 --chain-id 31337 --hardfork osaka \\
      --number 26578595 --timestamp 1796649587
  anvil --port 8545 --chain-id 31337 --hardfork osaka \\
      --fork-url https://mainnet.gateway.tenderly.co --fork-block-number 26578595
  python3 -I nox/vyper/tools/devnet.py http://127.0.0.1:8545 [--out DIR]

On a plain node $NOX is first copied in at its own address: the code of the
proxy and of its final implementation, and the storage slots the devnet
reads, as tools/nox_seed.py recorded them from mainnet at that block in
tools/nox_seed.json. Every address, block and time below is then the same
on either node, so every code pin holds on both.

Port 8545 is the one a development image booted with nonos-qemu --dev-chain
reaches, where its wallet lists the node as Local dev chain
(nox/vyper/docs/operations.md); any other port works with --dev-chain PORT.

Either node holds mainnet $NOX at 0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA,
running its final implementation; osaka has P256VERIFY (EIP-7951), which the
bond needs to check a TPM quote. Nothing is sent to mainnet: a fork only
reads state through the URL anvil was given. On the node, in order:

1. the first anvil account (the deployer) is set to nonce 0, and the thirteen
   contracts are sent exactly as deploy_plan.plan() plans them, one block
   each, then deploy_plan.self_check() reads the deployment back from the
   node;
2. the listed Uniswap V2 pair, a real holder, is impersonated (on the node
   only) to pay 1000 NOX to the second anvil account (the machine owner),
   25 NOX to the third (the buyer) and 100 NOX to the meter test payer;
3. the owner registers a machine on a TPM quote signed by a fixed P-256
   attestation key, under the genesis release of the
   quote image; seven days later the machine is warmed;
4. the owner lists a paid install signed by the machine operator, 25 NOX
   per install, and the buyer buys it;
5. the meter calldata of userland/nonos_nox_meter/tests/work_devnet.rs
   (approve, open, settle of one channel, the voucher signed by that test
   key) is sent from the payer and checked against the channel state.

It then writes, under DIR (the repository root when --out is not given):

  userland/nonos_nox_receipt/src/tests/fixtures/devnet_buy.json
      the buy receipt as eth_getTransactionReceipt returns it;
  userland/market_proofs/src/abi_v3/fixtures/devnet_work_reads.txt
      the Purchased log order, listing and buyer, then the raw return data
      of listingOf and orderOf, as "name hex" lines;
  userland/nonos_nox_meter/tests/fixtures/meter_devnet.txt
      the payer, the token and the three calls the node accepted;

and prints each contract with its address and block, for
userland/nonos_nox_config/src/deploy/devnet.rs. Every key, timestamp and
fee is fixed, so a rerun on a fresh node writes the same bytes."""

import argparse
import hashlib
import json
import os
import struct
import sys
import time
import urllib.request

import blake3
import boa
from cryptography.hazmat.primitives import hashes
from cryptography.hazmat.primitives.asymmetric import ec
from cryptography.hazmat.primitives.asymmetric.utils import Prehashed, decode_dss_signature
from eth_abi import decode, encode
from eth_keys import keys
from eth_utils import keccak, to_checksum_address

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import deploy_plan  # noqa: E402

SEED = os.path.join(os.path.dirname(os.path.abspath(__file__)), "nox_seed.json")
REPO = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
CHAIN, FORK_BLOCK = 31337, 26578595
# The timestamp of mainnet block FORK_BLOCK, where the block clock starts:
# the bond and the settlement keep the time of their deploy block as an
# immutable, so tools/code_pins.py deploys at the same times.
FORK_TIME = 1796649587
NOX = deploy_plan.NOX_MAINNET
PAIR = "0x07CE5889D2EB681Af3bD61db24Ab2602c502Bd1B"
DEPLOYER = "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266"
OWNER = "0x70997970C51812dc3A010C7d01b50e0d17dc79C8"
BUYER = "0x3C44CdDdB6a900fa2b585dd299e03d12FA4293BC"
E18 = 10**18
PRICE, BOND, STAKE = 25 * E18, 1000 * E18, 100 * E18
# Each block lands BLOCK_S after the one before; WARMUP is the bond warmup.
BLOCK_S, WARMUP = 12, 7 * 86400
GAS, MAX_FEE, TIP = 16_000_000, 10 * 10**9, 10**9

# The machine: fixed labels for this devnet only.
DIGEST = keccak(b"devnet release 0.9.3 pcr digest")
EK = keccak(b"devnet ek")
P256_N = 0xFFFFFFFF00000000FFFFFFFFFFFFFFFFBCE6FAADA7179E84F3B9CAC2FC632551
AK = ec.derive_private_key(int.from_bytes(keccak(b"devnet attestation key"), "big") % (P256_N - 1) + 1,
                           ec.SECP256R1())
OPERATOR = keys.PrivateKey(keccak(b"devnet operator"))
CAPSULES = [keccak(b"devnet capsule %d" % i) for i in range(2)]
REGISTRY_ROOT = keccak(b"devnet capsule registry")
UNIT_INSTALL = keccak(b"install")

# The meter test: userland/nonos_nox_meter/tests/work_devnet.rs.
METER_KEY = keys.PrivateKey(keccak(b"nonos meter devnet test key"))
PAYEE = "0x" + "bb" * 20
METER_LISTING = b"\x02" * 32
DEPOSIT, CUMULATIVE, EXPIRY = 100 * E18, 7 * E18, 1_799_000_000
UNIT_SECOND = keccak(b"second")

TAG = {k: keccak(f"NONOS.nox.{k}.v1".encode())
       for k in ("machine", "quote", "listing", "order", "channel")}
LISTING_T = "(uint8,uint8,bytes32,uint256,address,bytes32,bytes32,uint256,bytes32)"
STATEMENT_T = "(bytes32,uint8,bytes32,uint64,bytes32,bytes32,uint32)"
REGISTRATION_T = "(bytes32,bytes32,bytes32,address,address,bytes32,bytes32,uint64)"
POSTURE_T = "(bytes32,bytes32,uint8,bool,uint32,uint32)"
VOUCHER_T = "(bytes32,address,address,bytes32,bytes32,uint256,uint64,uint64,bytes32)"
DOMAIN_TYPEHASH = keccak(b"EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)")
STATEMENT_TYPEHASH = keccak(b"Statement(bytes32 machineId,uint8 kind,bytes32 subject,uint64 seq,"
                            b"bytes32 body,bytes32 release,uint32 attestation)")
VOUCHER_TYPEHASH = keccak(b"Voucher(bytes32 channelId,address payer,address payee,bytes32 listingId,"
                          b"bytes32 unit,uint256 cumulative,uint64 seq,uint64 expiry,bytes32 usageRoot)")
PURCHASED = keccak(b"Purchased(bytes32,bytes32,address,uint256,bool)")
CHANNEL_OPENED = keccak(b"ChannelOpened(bytes32,address,address,bytes32,uint256,uint64,uint64,address)")


class Node:
    """JSON-RPC to the local anvil node, with its block clock."""

    def __init__(self, url):
        self.url = url

    def __call__(self, method, *params):
        body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": list(params)})
        req = urllib.request.Request(self.url, body.encode(), {"Content-Type": "application/json"})
        with urllib.request.urlopen(req, timeout=120) as r:
            out = json.load(r)
        if "error" in out:
            raise SystemExit(f"{method}: {out['error']}")
        return out["result"]

    def send(self, sender, to, data, label):
        """One transaction from an unlocked or impersonated account, mined
        alone in the next block at the next fixed time; its receipt."""
        self.clock += BLOCK_S
        self("evm_setNextBlockTimestamp", self.clock)
        tx = {"from": sender, "data": "0x" + data.hex(), "gas": hex(GAS),
              "maxFeePerGas": hex(MAX_FEE), "maxPriorityFeePerGas": hex(TIP)}
        if to:
            tx["to"] = to
        h = self("eth_sendTransaction", tx)
        for _ in range(600):
            rc = self("eth_getTransactionReceipt", h)
            if rc:
                break
            time.sleep(0.05)
        else:
            raise SystemExit(f"{label}: no receipt for {h}")
        if int(rc["status"], 16) != 1:
            raise SystemExit(f"{label}: reverted in {h}")
        return rc

    def call(self, to, sig, types=(), values=(), out=None):
        data = keccak(text=sig)[:4] + encode(list(types), list(values))
        raw = bytes.fromhex(self("eth_call", {"to": to, "data": "0x" + data.hex()}, "latest")[2:])
        return decode(out, raw) if out else raw


def calldata(sig, *values):
    types = sig[sig.index("(") + 1:-1]
    return keccak(text=sig)[:4] + encode(split(types), list(values))


def split(inner):
    out, depth, cur = [], 0, ""
    for c in inner:
        if c == "," and depth == 0:
            out.append(cur)
            cur = ""
            continue
        depth += {"(": 1, ")": -1}.get(c, 0)
        cur += c
    return out + [cur] if cur else out


def quote(extra, digest):
    """A TPMS_ATTEST quote as tests/test_bond_tpm.py lays it out: one SHA-256
    bank selecting PCRs 0 to 15, the given extraData and PCR digest."""
    signer = b"\x00\x22" + b"\x0b" * 34
    q = struct.pack(">IH", 0xff544347, 0x8018) + struct.pack(">H", len(signer)) + signer
    q += struct.pack(">H", 32) + extra + b"\x00" * 16 + b"\x01" + b"\x00" * 8
    q += struct.pack(">I", 1) + struct.pack(">HB", 0x000b, 4) + b"\x03\xff\xff\x00"
    return q + struct.pack(">H", 32) + digest


def selection(q):
    start = 8 + struct.unpack(">H", q[6:8])[0] + 34 + 25
    return q[start:len(q) - 34]


def bound(challenge, posture):
    """binding.rs qualifying_data (nonos.attest.bind.v4)."""
    root, rset, vendor, enforcing, grants, devices = posture
    return blake3.blake3(b"nonos.attest.bind.v4" + challenge + root + rset
                         + bytes([vendor, int(enforcing)]) + struct.pack(">II", grants, devices)).digest()


def p256_sign(digest):
    """RFC 6979: the same key and digest give the same signature."""
    r, s = decode_dss_signature(AK.sign(digest, ec.ECDSA(Prehashed(hashes.SHA256()),
                                                         deterministic_signing=True)))
    return r.to_bytes(32, "big"), s.to_bytes(32, "big")


def eip712(key, name, verifying, struct_hash):
    domain = keccak(encode(["bytes32"] * 3 + ["uint256", "address"], [
        DOMAIN_TYPEHASH, keccak(name.encode()), keccak(b"1"), CHAIN, verifying]))
    sig = key.sign_msg_hash(keccak(b"\x19\x01" + domain + struct_hash))
    return sig.to_bytes()[:64] + bytes([sig.v + 27])


def fresh(node):
    info = node("anvil_nodeInfo")
    fork = (info.get("forkConfig") or {}).get("forkBlockNumber")
    if int(node("eth_chainId"), 16) != CHAIN:
        raise SystemExit(f"chain {int(node('eth_chainId'), 16)}, not {CHAIN}: start anvil with --chain-id {CHAIN}")
    if fork not in (FORK_BLOCK, None):
        raise SystemExit(f"a fork of block {fork}, not of mainnet block {FORK_BLOCK}")
    if int(info["currentBlockNumber"], 16) != FORK_BLOCK:
        raise SystemExit(f"the node is not at block {FORK_BLOCK}: start a fresh node at it")
    node.clock = int(info["currentBlockTimestamp"])
    if node.clock != FORK_TIME:
        raise SystemExit(f"block time {node.clock}, not {FORK_TIME}")
    if fork is None:
        seed(node)


def seed(node):
    """$NOX on a plain node, as tools/nox_seed.json holds it, at the address
    and with the code mainnet has; the deploy then checks the token as on a
    fork (deploy_plan.final_ok)."""
    with open(SEED) as f:
        held = json.load(f)
    if held["block"] != FORK_BLOCK or held["proxy"] != NOX.lower():
        raise SystemExit(f"{SEED} is not $NOX at block {FORK_BLOCK}")
    for addr, acct in held["accounts"].items():
        node("anvil_setCode", addr, acct["code"])
        for slot, value in acct["storage"].items():
            node("anvil_setStorageAt", addr, slot, value)


def config():
    """The deployment inputs of the devnet set: the deployer at nonce 0 and
    the configuration deploy_plan.plan() takes. tools/escrow_pins.py deploys
    from the same inputs."""
    q = quote(b"\x00" * 32, DIGEST)
    return {
        "deployer": DEPLOYER, "nonce": 0, "token": NOX,
        "team": DEPLOYER,
        "genesis_images": [{"pcr_select_hash": hashlib.sha256(selection(q)).hexdigest(),
                            "pcr_digest": DIGEST.hex(),
                            "capsule_measurements": [c.hex() for c in CAPSULES]}],
        "min_bond": BOND, "bond_cap_start": 10**25, "bond_cap_ceiling": 10**27,
        "cap_start": 10**25, "cap_ceiling": 10**27, "jury_fee": 50 * E18,
        "registry_jury_fee": 50 * E18, "registry_stake": 100 * E18,
        "bounty_jury_fee": 50 * E18, "tpm_jury_fee": 50 * E18, "escrow_cap_start": 10**25, "escrow_cap_ceiling": 10**27,
    }


def deploy(node):
    """The thirteen contracts, as planned, from the deployer at nonce 0."""
    node("anvil_setNonce", DEPLOYER, "0x0")
    q = quote(b"\x00" * 32, DIGEST)
    rset = deploy_plan.release_set([c.hex() for c in CAPSULES])
    cfg = config()
    boa.fork(node.url, block_identifier="latest", allow_dirty=True, cache_dir=None)
    plan = deploy_plan.plan(cfg)
    blocks = {}
    for tx in plan["transactions"]:
        rc = node.send(DEPLOYER, None, bytes.fromhex(tx["data"][2:]), tx["contract"])
        if to_checksum_address(rc["contractAddress"]) != tx["address"]:
            raise SystemExit(f"{tx['contract']} landed at {rc['contractAddress']}, planned {tx['address']}")
        blocks[tx["contract"]] = int(rc["blockNumber"], 16)
    boa.fork(node.url, block_identifier="latest", allow_dirty=True, cache_dir=None)
    deploy_plan.self_check(plan)
    at = {tx["contract"]: tx["address"] for tx in plan["transactions"]}
    image = deploy_plan.release_id(hashlib.sha256(selection(q)).hexdigest(), DIGEST.hex())
    return at, blocks, plan["genesis_releases"][0], image, rset


def ak_point():
    pub = AK.public_key().public_numbers()
    return AK, pub.x.to_bytes(32, "big"), pub.y.to_bytes(32, "big")


def fund(node, meter_payer):
    """NOX from the pair, a real holder, impersonated on this node only."""
    node("anvil_impersonateAccount", PAIR)
    node("anvil_setBalance", PAIR, hex(10 * E18))
    op = OPERATOR.public_key.to_checksum_address()
    for who, amount in ((op, BOND), (BUYER, PRICE), (meter_payer, DEPOSIT)):
        node.send(PAIR, NOX, calldata("transfer(address,uint256)", who, amount), "fund")
    node("anvil_stopImpersonatingAccount", PAIR)


def register(node, at, release, image, rset):
    """The machine registered by its operator, which the bond requires as
    the sender, for the owner, on a quote of the genesis image, then warmed
    after the warmup. The operator is impersonated on this node only."""
    bond = at["NoxMachineBond"]
    op = OPERATOR.public_key.to_checksum_address()
    mid = keccak(encode(["bytes32", "bytes32"], [TAG["machine"], EK]))
    ref = int(node("eth_blockNumber"), 16)
    ref_hash = bytes.fromhex(node("eth_getBlockByNumber", hex(ref), False)["hash"][2:])
    challenge = hashlib.sha256(encode(
        ["bytes32", "uint256", "address", "bytes32", "address", "uint64", "bytes32"],
        [TAG["quote"], CHAIN, bond, mid, op, ref, ref_hash])).digest()
    posture = (REGISTRY_ROOT, rset, 2, True, 0, 0)
    q = quote(bound(challenge, posture), DIGEST)
    r, s = p256_sign(hashlib.sha256(q).digest())
    _, x, y = ak_point()
    reg = (EK, x, y, op, OWNER, image, b"\x00" * 32, ref)
    node("anvil_impersonateAccount", op)
    node("anvil_setBalance", op, hex(E18))
    node.send(op, NOX, calldata("approve(address,uint256)", bond, BOND), "approve bond")
    node.send(op, bond, calldata(f"register({REGISTRATION_T},{POSTURE_T},bytes,bytes32,bytes32,"
                                    "uint256)", reg, posture, q, r, s, BOND), "register")
    node("anvil_stopImpersonatingAccount", op)
    node.clock += WARMUP
    node.send(DEPLOYER, bond, calldata("warm(bytes32)", mid), "warm")
    (active,) = node.call(bond, "isActive(bytes32)", ["bytes32"], [mid], ["bool"])
    (seat,) = node.call(bond, "seatLock()", out=["uint256"])
    if not active or STAKE < seat:
        raise SystemExit(f"machine active {active}, seat lock {seat}")
    assert bytes.fromhex(release[2:]) == keccak(encode(["bytes32"] * 3, [
        keccak(b"NONOS.nox.release.v1"), image, rset]))
    return mid


def list_and_buy(node, at, mid, release):
    """A paid install listed by the owner under the operator statement, and
    bought by the buyer; the buy receipt and the listing id."""
    work = at["NoxWorkSettlement"]
    listing = (1, 1, UNIT_INSTALL, PRICE, OWNER, keccak(b"sealed tests"), b"\x00" * 32, STAKE, b"\x00" * 32)
    lid = keccak(encode(["bytes32", "uint256", "address", "bytes32", "bytes32", "bytes32"],
                        [TAG["listing"], CHAIN, work, mid, listing[5], listing[8]]))
    st = (mid, 1, lid, 0, keccak(encode([LISTING_T], [listing])), bytes.fromhex(release[2:]), 0)
    sig = eip712(OPERATOR, "NONOS Bond", at["NoxMachineBond"],
                 keccak(encode(["bytes32", STATEMENT_T], [STATEMENT_TYPEHASH, st])))
    node.send(OWNER, work, calldata(f"list({LISTING_T},{STATEMENT_T},bytes)", listing, st, sig), "list")
    node.send(BUYER, NOX, calldata("approve(address,uint256)", work, PRICE), "approve buy")
    rc = node.send(BUYER, work, calldata("buy(bytes32,uint256)", lid, PRICE), "buy")
    return rc, lid


def work_reads(node, at, rc):
    log = [g for g in rc["logs"] if g["topics"][0] == "0x" + PURCHASED.hex()][0]
    order, listing, buyer = (t[2:] for t in log["topics"][1:])
    work = at["NoxWorkSettlement"]
    lw = node.call(work, "listingOf(bytes32)", ["bytes32"], [bytes.fromhex(listing)])
    ow = node.call(work, "orderOf(bytes32)", ["bytes32"], [bytes.fromhex(order)])
    if (len(lw), len(ow)) != (13 * 32, 5 * 32):
        raise SystemExit(f"listingOf {len(lw)} bytes, orderOf {len(ow)} bytes")
    return (f"order {order}\nlisting {listing}\nbuyer {buyer}\n"
            f"listing_words {lw.hex()}\norder_words {ow.hex()}\n")


def meter(node, at):
    """The meter calls of one channel, sent and checked: the payer approves
    and opens, anyone settles the payer-signed voucher."""
    work = at["NoxWorkSettlement"]
    payer = METER_KEY.public_key.to_checksum_address()
    approve = calldata("approve(address,uint256)", work, DEPOSIT)
    opened = calldata("open(address,bytes32,uint256,uint64,address)", PAYEE, METER_LISTING, DEPOSIT, EXPIRY, payer)
    node("anvil_impersonateAccount", payer)
    node("anvil_setBalance", payer, hex(E18))
    node.send(payer, NOX, approve, "meter approve")
    rc = node.send(payer, work, opened, "meter open")
    node("anvil_stopImpersonatingAccount", payer)
    cid = bytes.fromhex([g for g in rc["logs"] if g["topics"][0] == "0x" + CHANNEL_OPENED.hex()][0]
                        ["topics"][1][2:])
    want = keccak(encode(["bytes32", "uint256", "address", "address", "address", "bytes32", "uint64"],
                         [TAG["channel"], CHAIN, work, payer, PAYEE, METER_LISTING, 0]))
    if cid != want:
        raise SystemExit(f"channel {cid.hex()}, expected {want.hex()}")
    v = (cid, payer, PAYEE, METER_LISTING, UNIT_SECOND, CUMULATIVE, 1, EXPIRY, b"\x00" * 32)
    sig = eip712(METER_KEY, "NONOS Settlement", work, keccak(encode(["bytes32"] + split(VOUCHER_T[1:-1]),
                                                                     [VOUCHER_TYPEHASH] + list(v))))
    settled = calldata(f"settle({VOUCHER_T}[],bytes[])", [v], [sig])
    node.send(DEPLOYER, work, settled, "meter settle")
    got = [node.call(work, f, ["bytes32"], [cid], ["uint256"])[0] for f in ("deposited(bytes32)", "settled(bytes32)")]
    (credit,) = node.call(work, "credit(address)", ["address"], [PAYEE], ["uint256"])
    if got != [DEPOSIT, CUMULATIVE] or credit != CUMULATIVE - CUMULATIVE // 10:
        raise SystemExit(f"channel deposited, settled {got}, payee credit {credit}")
    return (f"payer {payer[2:].lower()}\nnox {NOX[2:].lower()}\napprove {approve.hex()}\n"
            f"open {opened.hex()}\nsettle {settled.hex()}\n")


def write(root, rel, text):
    path = os.path.join(root, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(text)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("url", help="the local anvil node, http://127.0.0.1:PORT")
    ap.add_argument("--out", default=REPO, help="the directory the fixtures are written under")
    a = ap.parse_args()
    if not a.url.startswith("http://127.0.0.1:"):
        raise SystemExit("only a local node at 127.0.0.1")
    node = Node(a.url)
    fresh(node)
    at, blocks, release, image, rset = deploy(node)
    fund(node, METER_KEY.public_key.to_checksum_address())
    mid = register(node, at, release, image, rset)
    rc, _ = list_and_buy(node, at, mid, release)
    write(a.out, "userland/nonos_nox_receipt/src/tests/fixtures/devnet_buy.json",
          json.dumps(rc, separators=(",", ":")) + "\n")
    write(a.out, "userland/market_proofs/src/abi_v3/fixtures/devnet_work_reads.txt", work_reads(node, at, rc))
    write(a.out, "userland/nonos_nox_meter/tests/fixtures/meter_devnet.txt", meter(node, at))
    for name in deploy_plan.ORDER:
        print(f"{name} {at[name]} block {blocks[name]}")
    print(f"machine 0x{mid.hex()} release {release}")


if __name__ == "__main__":
    main()
