#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The deployment of the whole NOX set, planned for the deployer to send.

Run by the deployer only; this repository never deploys or sends a
transaction. The set runs on the existing $NOX token
(0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA on Ethereum mainnet): no new
token is deployed and holders claim nothing. From a configuration (the
token, the team address, the enrolment roots, the genesis
release images and the amounts), the deployer address and its next
nonce, it:

- compiles every contract with the pinned vyper and checks the pinned code
  hashes (NoxV4Openings in NoxV4Verifier, NoxQuoteCheck in the bond,
  NoxDepositForwarder in NoxChunkEscrow);
- computes each genesis release id from its published image (PCR selection
  hash and PCR digest), so anyone can recompute it;
- predicts every address from the nonces of the deployer and builds each
  the arguments of the constructor, the pairings included;
- sends the twelve transactions in a local EVM from the same deployer and
  nonces, the pairing check of every constructor included, and runs the
  self-check on the result.

The proof bounty is a client of the bond and the jury, each of which fixes
its clients at construction: the bond names the predicted address of the bounty,
the jury names it after the registry, and the bounty, deployed after both,
refuses to deploy unless both name it. The chunk escrow is no client of
either; its deposit forwarder is deployed first naming the escrow
predicted address, and the escrow refuses any forwarder but that one, byte
for byte. The listing registry names the bond at construction and is no
client of it (it only reads isActive and operatorOf); the proof anchor
takes nothing. The bounty, forwarder and escrow come after the first
seven, and the registry and anchor after those, so each earlier contract
keeps the nonce and address it had before the later ones were added.

The token must have 18 decimals and a total supply below 2**61 * 10**9 base
units, the records of the bound NOX Shield need (values in units of 10**9, each
below 2**61). $NOX supply, about 795.46 million NOX, is about 2.9 times
below it, and the final $NOX implementation cannot mint. On mainnet the
plan also requires $NOX to run its final implementation, since the set
holdings are only as safe as the powers of the token allow. Three checks, read
on chain, each refusing with what it observed: the code behind the
the EIP-1967 implementation slot of the proxy equals the pinned runtime of the final
implementation (tools/final_token_pin.json: its keccak with the two
self-address immutables masked); the upgrade path is closed (the EIP-1967
admin slot is zero, and upgradeToAndCall from the Safe reverts); and
noxVersion() is "NONOS_NOX_FINAL". The string alone proves nothing, so it
is the last check, not the only one. A configuration may waive all three
only with "token_final_required": false, which the fork test of the current
live token sets.

`plan(config)` returns the transactions and the runtime code hash of each
contract; `self_check(plan)` checks a deployment against it: each address
holds that runtime code (followed by its immutable data, which includes the
deployment time and so is read back through the getters), and every
pairing and parameter reads back. Usage:
  deploy_plan.py CONFIG.json > PLAN.json"""

import functools
import json
import os
import subprocess
import sys

import boa
import rlp
from boa.util.abi import Address
from eth_abi import encode
from eth_utils import keccak, to_checksum_address

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
SRC = os.path.join(ROOT, "src")
IMAGE_TAG = keccak(b"NONOS.nox.image.v1")
ORDER = ["NoxV4Openings", "NoxV4Verifier", "NoxQuoteCheck",
         "NoxMachineBond", "NoxWorkSettlement", "NoxJury", "NoxReleaseRegistry",
         "NoxProofBounty", "NoxDepositForwarder", "NoxChunkEscrow",
         "NoxListingRegistry", "NoxProofAnchor", "NoxEnrolment"]
# The create_minimal_proxy_to initcode of Vyper around the address of the forwarder:
# what the deposit addresses of the escrow are CREATE2 of.
CLONE_HEAD = bytes.fromhex("602d3d8160093d39f3363d3d373d3d3d363d73")
CLONE_TAIL = bytes.fromhex("5af43d82803e903d91602b57fd5bf3")
# The escrow constants of the OS (userland/nonos_nox_config/src/escrow.rs).
OS_MAX_DELIVERY, OS_DISPUTE_WINDOW = 7 * 86400, 3 * 86400
# The MAX_URL of the OS (userland/settle_proto/src/fetch/form.rs), its listing
# domain name (nonos_nox_config domain/consts.rs LISTING) and its one anchor
# kind (capsule_wallet_nonos intent/entry_release.rs).
OS_MAX_URL, OS_LISTING_NAME, OS_ANCHOR_KIND = 256, "NONOS Listing", 1
NOX_MAINNET = "0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA"
SUPPLY_BOUND = 2**61 * 10**9
FINAL_VERSION = "NONOS_NOX_FINAL"
SAFE = "0x3a52ea60F61036Afbbec25F46a64485Ac4477Ccc"
IMPL_SLOT = 0x360894a13ba1a3210667c828492db98dca3e2076cc3735a920a3ca505d382bbc
ADMIN_SLOT = 0xb53127684a568b3173ae13b9f8a6016e243e63b6e8ee1178d6a717850b5d6103
with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "final_token_pin.json")) as _f:
    FINAL_PIN = json.load(_f)


@functools.lru_cache(maxsize=None)
def compiled(name, fmt):
    """The output of the pinned compiler for one contract, once per process: the
    sources do not change while a plan is made and checked."""
    return subprocess.run(["vyper", "-p", SRC, "-f", fmt, os.path.join(SRC, name + ".vy")],
                          capture_output=True, text=True, check=True).stdout.strip()


def address_at(deployer, nonce):
    return to_checksum_address(keccak(rlp.encode([bytes.fromhex(deployer[2:]), nonce]))[12:])


def release_id(pcr_select_hash, pcr_digest):
    """keccak256(abi.encode(image tag, SHA-256 of the PCR selection, PCR
    digest)): what a TPM quote of that image proves, recomputable by anyone
    from the published image."""
    return keccak(encode(["bytes32"] * 3, [IMAGE_TAG, bytes.fromhex(pcr_select_hash),
                                           bytes.fromhex(pcr_digest)]))


def release_set(measurements):
    """release_set.rs: BLAKE3 over the domain, the count of distinct capsule
    measurements (u32 BE), then each distinct one once, ascending."""
    import blake3
    distinct = sorted({bytes.fromhex(m) for m in measurements})
    return blake3.blake3(b"nonos.attest.release-set.v1" + len(distinct).to_bytes(4, "big")
                         + b"".join(distinct)).digest()


def genesis_release(image):
    """The identity of a genesis release, as the bond computes it: keccak256 of the
    release tag, the image id and the release set of the capsules of the image,
    each recomputable from the published, reproducible image."""
    img = release_id(image["pcr_select_hash"], image["pcr_digest"])
    return keccak(encode(["bytes32"] * 3, [keccak(b"NONOS.nox.release.v1"), img,
                                           release_set(image["capsule_measurements"])]))


def pinned(name, const):
    with open(os.path.join(SRC, name)) as f:
        for line in f:
            if line.startswith(const + ":"):
                return line.split("=")[1].strip().removeprefix("0x")
    raise ValueError(const)


def plan(cfg):
    """The ordered transactions and what each address must hold after."""
    for name, const, target in (("NoxV4Verifier.vy", "OPENINGS_CODEHASH", "NoxV4Openings"),
                                ("bond_state.vy", "QUOTE_CHECK_CODEHASH", "NoxQuoteCheck"),
                                ("NoxChunkEscrow.vy", "FORWARDER_CODEHASH", "NoxDepositForwarder")):
        got = keccak(bytes.fromhex(compiled(target, "bytecode_runtime")[2:])).hex()
        if got != pinned(name, const):
            raise SystemExit(f"{target}'s code hash {got} is not the {const} pinned in {name}")
    if "treasury" in cfg:
        # Review T1: what went to a treasury is burned; the set names no
        # recipient but the team, so a configuration naming one is stale.
        raise SystemExit("treasury: the set burns what a treasury received; remove it")
    me, n = to_checksum_address(cfg["deployer"]), int(cfg["nonce"])
    at = {name: address_at(me, n + i) for i, name in enumerate(ORDER)}
    genesis = [genesis_release(g) for g in cfg["genesis_images"]]
    roots = [bytes.fromhex(r) for r in cfg["enrol_roots"]]
    token = to_checksum_address(cfg["token"])
    args = {
        "NoxV4Openings": ([], []),
        "NoxV4Verifier": (["address"], [at["NoxV4Openings"]]),
        "NoxQuoteCheck": ([], []),
        "NoxMachineBond": (["address"] * 5 + ["address[]", "bytes32[]", "bytes32[]"] + ["uint256"] * 3
                           + ["address"],
                           [token, at["NoxWorkSettlement"], at["NoxJury"],
                            at["NoxReleaseRegistry"], at["NoxQuoteCheck"],
                            [at["NoxProofBounty"]], roots, genesis,
                            int(cfg["min_bond"]), int(cfg["bond_cap_start"]),
                            int(cfg["bond_cap_ceiling"]), at["NoxEnrolment"]]),
        "NoxWorkSettlement": (["address"] * 4 + ["uint256"] * 3,
                              [token, at["NoxMachineBond"], at["NoxJury"], cfg["team"],
                               int(cfg["cap_start"]), int(cfg["cap_ceiling"]), int(cfg["jury_fee"])]),
        "NoxJury": (["address", "address", "address[]"],
                    [at["NoxMachineBond"], at["NoxWorkSettlement"],
                     [at["NoxReleaseRegistry"], at["NoxProofBounty"], at["NoxEnrolment"]]]),
        "NoxReleaseRegistry": (["address"] * 2 + ["uint256"] * 2,
                               [at["NoxMachineBond"], at["NoxJury"],
                                int(cfg["registry_jury_fee"]), int(cfg["registry_stake"])]),
        "NoxProofBounty": (["address"] * 2 + ["uint256"],
                           [at["NoxMachineBond"], at["NoxJury"],
                            int(cfg["bounty_jury_fee"])]),
        "NoxDepositForwarder": (["address"], [at["NoxChunkEscrow"]]),
        "NoxChunkEscrow": (["address"] * 3 + ["uint256"] * 2,
                           [token, at["NoxDepositForwarder"], cfg["team"],
                            int(cfg["escrow_cap_start"]), int(cfg["escrow_cap_ceiling"])]),
        "NoxListingRegistry": (["address"], [at["NoxMachineBond"]]),
        "NoxProofAnchor": ([], []),
        "NoxEnrolment": (["address", "address", "uint256"],
                         [at["NoxMachineBond"], at["NoxJury"], int(cfg["enrol_jury_fee"])]),
    }
    txs = []
    for i, name in enumerate(ORDER):
        types, values = args[name]
        data = bytes.fromhex(compiled(name, "bytecode")[2:]) + encode(types, values)
        txs.append({"nonce": n + i, "contract": name, "to": None, "value": 0,
                    "data": "0x" + data.hex(), "address": at[name]})
    runtime = {name: "0x" + keccak(bytes.fromhex(compiled(name, "bytecode_runtime")[2:])).hex()
               for name in ORDER}
    out = {"deployer": me, "genesis_releases": ["0x" + g.hex() for g in genesis],
           "transactions": txs, "runtime_hashes": runtime, "config": cfg}
    if boa.env.evm.get_code(Address(token)):
        token_ok(token, cfg.get("token_final_required", True))
    with boa.env.anchor():
        boa.env.evm.vm.state.set_nonce(bytes.fromhex(me[2:]), n)
        for tx in txs:
            with boa.env.prank(me):
                addr, _ = boa.env.deploy_code(bytecode=bytes.fromhex(tx["data"][2:]))
            if str(addr) != tx["address"]:
                raise SystemExit(f"{tx['contract']} landed at {addr}, planned {tx['address']}")
        self_check(out)
    return out


def _at(name, address):
    abi = json.loads(compiled(name, "abi"))
    from boa.contracts.abi.abi_contract import ABIContractFactory
    return ABIContractFactory.from_abi_dict(abi, name=name).at(address)


def token_ok(token, final_required=True):
    """The token the set will hold: for mainnet $NOX, its final implementation,
    checked first so that no answer from other code is read; then 18 decimals
    and a supply under the bound."""
    from boa.contracts.abi.abi_contract import ABIContractFactory
    erc20 = [{"type": "function", "name": n, "inputs": [], "stateMutability": "view",
              "outputs": [{"type": t, "name": ""}]}
             for n, t in (("decimals", "uint8"), ("totalSupply", "uint256"), ("noxVersion", "string"))]
    t = ABIContractFactory.from_abi_dict(erc20, name="NOX").at(token)
    if final_required and token.lower() == NOX_MAINNET.lower():
        final_ok(token, t)
    if t.decimals() != 18:
        raise SystemExit(f"{token}: {t.decimals()} decimals, the set needs 18")
    if t.totalSupply() >= SUPPLY_BOUND:
        raise SystemExit(f"{token}: supply {t.totalSupply()} is not below {SUPPLY_BOUND}")
    return t


def final_ok(token, t):
    """$NOX runs its final implementation: the pinned code, a closed upgrade
    path, and only then the version string. Refuses with what it observed."""
    impl = to_checksum_address(boa.env.evm.get_storage(Address(token), IMPL_SLOT).to_bytes(32, "big")[12:])
    code = bytearray(boa.env.evm.get_code(Address(impl)))
    if len(code) != FINAL_PIN["runtime_length"]:
        raise SystemExit(f"{token}: implementation {impl} has code of {len(code)} bytes, expected the "
                         f"final implementation's {FINAL_PIN['runtime_length']}")
    for imm in FINAL_PIN["immutables"]:
        start, length = imm["span"]
        word = bytes(code[start:start + length])
        # Both words are OpenZeppelin UUPSUpgradeable.__self: address(this) at construction.
        if word != bytes(12) + bytes.fromhex(impl[2:]):
            raise SystemExit(f"{token}: immutable {imm['name']} at byte {start} holds 0x{word.hex()}, "
                             f"expected {imm['expected']} {impl}")
        code[start:start + length] = bytes(length)
    got = "0x" + keccak(bytes(code)).hex()
    if got != FINAL_PIN["runtime_keccak_masked"]:
        raise SystemExit(f"{token}: implementation {impl} has code {got} ({len(code)} bytes), expected the "
                         f"final implementation {FINAL_PIN['runtime_keccak_masked']} "
                         f"({FINAL_PIN['runtime_length']} bytes)")
    admin = boa.env.evm.get_storage(Address(token), ADMIN_SLOT)
    if admin != 0:
        raise SystemExit(f"{token}: EIP-1967 admin slot holds {admin:#x}, expected 0")
    data = keccak(text="upgradeToAndCall(address,bytes)")[:4] + encode(["address", "bytes"], [impl, b""])
    with boa.env.anchor():
        try:
            boa.env.raw_call(token, sender=SAFE, data=data)
            opened = True
        except Exception:
            opened = False
    if opened:
        raise SystemExit(f"{token}: upgradeToAndCall from the Safe {SAFE} succeeded; the upgrade path is open")
    if t.noxVersion() != FINAL_VERSION:
        raise SystemExit(f"{token}: noxVersion() is {t.noxVersion()}, expected {FINAL_VERSION}")


def self_check(p):
    """A deployment matches plan `p`: each address holds the planned runtime
    code followed only by its immutable data, and every pairing and
    parameter reads back. Raises on the first difference. Works on the local
    EVM or, read-only, on a fork of the chain it was sent to."""
    a = {tx["contract"]: tx["address"] for tx in p["transactions"]}
    for name, want in p["runtime_hashes"].items():
        rt = bytes.fromhex(compiled(name, "bytecode_runtime")[2:])
        code = boa.env.evm.get_code(Address(a[name]))
        assert code[:len(rt)] == rt and "0x" + keccak(rt).hex() == want, f"{name}: other code"
    c = p["config"]
    v, b = _at("NoxV4Verifier", a["NoxV4Verifier"]), _at("NoxMachineBond", a["NoxMachineBond"])
    s, j = _at("NoxWorkSettlement", a["NoxWorkSettlement"]), _at("NoxJury", a["NoxJury"])
    r = _at("NoxReleaseRegistry", a["NoxReleaseRegistry"])
    q, e = _at("NoxProofBounty", a["NoxProofBounty"]), _at("NoxChunkEscrow", a["NoxChunkEscrow"])
    f = _at("NoxDepositForwarder", a["NoxDepositForwarder"])
    lr, pa = _at("NoxListingRegistry", a["NoxListingRegistry"]), _at("NoxProofAnchor", a["NoxProofAnchor"])
    en = _at("NoxEnrolment", a["NoxEnrolment"])
    dom = lr.eip712Domain()
    t = token_ok(c["token"], c.get("token_final_required", True))
    eq = lambda x, y: str(x).lower() == str(y).lower()
    checks = [
        ("verifier openings", eq(v.openings(), a["NoxV4Openings"])),
        ("verifier releases no funds", v.RELEASES_FUNDS() is False),
        ("bond settlement", eq(b.settlement(), a["NoxWorkSettlement"])),
        ("bond jury", eq(b.jury(), a["NoxJury"])),
        ("bond registry", eq(b.registry(), a["NoxReleaseRegistry"])),
        ("bond quote check", eq(b.quoteCheck(), a["NoxQuoteCheck"])),
        ("token decimals", t.decimals() == 18),
        ("token supply under the shield bound", t.totalSupply() < SUPPLY_BOUND),
        ("bond token", eq(b.nox(), c["token"])),
        ("bond minimum", b.minBond() == int(c["min_bond"])),
        ("bond genesis", ["0x" + bytes(b.genesisReleases(i)).hex()
                          for i in range(len(p["genesis_releases"]))] == p["genesis_releases"]),
        ("registry is the bond's client", b.isClient(a["NoxReleaseRegistry"])),
        ("settlement bond", eq(s.bond(), a["NoxMachineBond"])),
        ("settlement jury", eq(s.jury(), a["NoxJury"])),
        ("settlement token", eq(s.nox(), c["token"])),
        ("settlement team", eq(s.team(), c["team"])),
        ("settlement jury fee", s.juryFee() == int(c["jury_fee"])),
        ("jury bond", eq(j.bond(), a["NoxMachineBond"])),
        ("jury settlement", eq(j.settlement(), a["NoxWorkSettlement"])),
        ("registry bond", eq(r.bond(), a["NoxMachineBond"])),
        ("registry jury", eq(r.jury(), a["NoxJury"])),
        ("registry fee and stake", (r.juryFee(), r.stake())
         == (int(c["registry_jury_fee"]), int(c["registry_stake"]))),
        ("bounty is the bond's client", b.isClient(a["NoxProofBounty"])),
        ("jury clients", [j.clients(i) for i in range(4)] == [
            to_checksum_address(a["NoxReleaseRegistry"]), to_checksum_address(a["NoxProofBounty"]),
            to_checksum_address(a["NoxEnrolment"]), "0x" + "00" * 20]),
        ("bond enrolment", eq(b.enrolment(), a["NoxEnrolment"])),
        ("enrolment is no client of the bond", not b.isClient(a["NoxEnrolment"])),
        ("enrolment bond", eq(en.bond(), a["NoxMachineBond"])),
        ("enrolment jury", eq(en.jury(), a["NoxJury"])),
        ("enrolment jury fee", en.juryFee() == int(c["enrol_jury_fee"])),
        ("bounty bond", eq(q.bond(), a["NoxMachineBond"])),
        ("bounty jury", eq(q.jury(), a["NoxJury"])),
        ("bounty token", eq(q.nox(), c["token"])),
        ("bounty jury fee", q.juryFee() == int(c["bounty_jury_fee"])),
        ("forwarder escrow", eq(f.escrow(), a["NoxChunkEscrow"])),
        ("escrow forwarder", eq(e.forwarder(), a["NoxDepositForwarder"])),
        ("escrow deposit initcode", bytes(e.FORWARDER_INITCODE_HASH()) == keccak(
            CLONE_HEAD + bytes.fromhex(a["NoxDepositForwarder"][2:]) + CLONE_TAIL)),
        ("escrow token", eq(e.nox(), c["token"])),
        ("escrow team", eq(e.team(), c["team"])),
        ("escrow cap", (e.cap_start(), e.cap_ceiling())
         == (int(c["escrow_cap_start"]), int(c["escrow_cap_ceiling"]))),
        ("escrow times are the OS's", (e.MAX_DELIVERY(), e.DISPUTE_WINDOW())
         == (OS_MAX_DELIVERY, OS_DISPUTE_WINDOW)),
        ("listing registry bond", eq(lr.bond(), a["NoxMachineBond"])),
        ("listing registry is no client of the bond", not b.isClient(a["NoxListingRegistry"])),
        ("listing registry uri bound is the OS's", lr.MAX_URI() == OS_MAX_URL),
        ("listing registry domain is the OS's", (dom[0], dom[1], dom[2], dom[3])
         == (b"\x0f", OS_LISTING_NAME, "1", boa.env.evm.patch.chain_id)
         and eq(dom[4], a["NoxListingRegistry"])),
        ("proof anchor kind is the OS's", pa.RELEASE_PROOF() == OS_ANCHOR_KIND),
    ]
    bad = [n for n, ok in checks if not ok]
    assert not bad, f"self-check failed: {bad}"
    return [n for n, _ in checks]


if __name__ == "__main__":
    with open(sys.argv[1]) as f:
        print(json.dumps(plan(json.load(f)), indent=1))
