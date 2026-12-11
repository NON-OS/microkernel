# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The OS contract tables against the Vyper set, the source of truth.
Every contract in src/ is compiled with the pinned vyper, and every entry of
the tables in userland that names one of them must be one of its functions
or events: the kinds.rs of settle_proto (each call signature and selector, a
state-changing function), views.rs (each view signature, selector and
argument forms, a view or pure function), market/topics.rs (each event
signature, topic0 and indexed parameters, on the contract whose decoder
reads it). An OS contract slot is served by a contract here, has no source
here, or is exempt with its reason; a slot in none of these fails, so a new
one is classified. A call whose ABI type Vyper cannot declare is served by
a twin of the same calldata and the fallback of the contract (DISPATCHED), and
the Delivered log of the escrow, which settle_proto reads outside the market
feed, is held to NoxChunkEscrow too, and the listing registry Published
and Withdrawn logs (registry_log.rs) and its releaseOf and the anchor
anchoredAt answers (the landed check of the wallet) to NoxListingRegistry and
NoxProofAnchor. The bond of the Listing market shares the Bond slot with
NoxMachineBond (capsule_wallet_nonos publisher/market.rs); its kinds and
views are listed below and must stay absent from NoxMachineBond."""

import json
import os
import re
import subprocess

import pytest
from eth_hash.auto import keccak

from conftest import HERE, SRC

REPO = os.path.normpath(os.path.join(HERE, "..", "..", ".."))
USERLAND = os.path.join(REPO, "userland")
PROTO = os.path.join(USERLAND, "settle_proto", "src")

# Each config slot (nonos_nox_config Contract) a contract in src/ serves.
SERVED = {
    "Settlement": "NoxWorkSettlement",
    "PublisherBond": "NoxMachineBond",
    "Jury": "NoxJury",
    "ReleaseRegistry": "NoxReleaseRegistry",
    "Escrow": "NoxChunkEscrow",
    "ProofBounty": "NoxProofBounty",
    "ListingRegistry": "NoxListingRegistry",
    "ProofAnchor": "NoxProofAnchor",
    "TpmChallenge": "NoxTpmChallenge",
}
# Slots a contract here would serve whose OS entries follow another contract.
EXEMPT = {
    "ShieldPool": "deployed Sepolia pool (Solidity); the Vyper NoxShieldPool ABI differs and "
                  "is aligned separately",
}
# The slots no contract in src/ serves: the deployed token and the Solidity
# the amount policy of the pool (docs/nox/os-contracts.md).
NO_SOURCE = {"NoxToken", "AmountPolicy"}
# Calls whose ABI type Vyper has no form for, by the signature of the OS: the
# contract, and the twin it declares instead, whose calldata is the same
# bytes (a static array of dynamic values encodes as a tuple of them). The
# the fallback of the contract serves the selector of the OS (tests/test_bounty.py
# test_the_os_seal_call_reaches_seal).
DISPATCHED = {
    "seal(bytes32,bytes32,bytes[5])": ("NoxProofBounty",
                                       "seal(bytes32,bytes32,(bytes,bytes,bytes,bytes,bytes))"),
}
# The bond of the Listing market, in the Bond slot: kinds and views by number.
# No Vyper source: the Listing bond is not built.
LISTING_BOND_KINDS = {2, 3, 4, 5}
LISTING_BOND_VIEWS = {30, 32, 33}
# Which market decoder reads the logs of which contract.
DECODERS = {"settle.rs": "NoxWorkSettlement", "jury.rs": "NoxJury",
            "bond.rs": "NoxMachineBond", "proof.rs": "NoxProofBounty"}
# A view argument form (settle_proto view.rs Arg) and the ABI types it fits.
FORMS = {"A": {"address"}, "W": {"bytes32", "uint256"}, "U8": {"uint8"}, "U64": {"uint64"},
         "Bool": {"bool"}}


def read(*path):
    with open(os.path.join(*path)) as f:
        return f.read()


def canonical(param):
    t = param["type"]
    if t.startswith("tuple"):
        return "(" + ",".join(canonical(c) for c in param["components"]) + ")" + t[len("tuple"):]
    return t


def signature(entry):
    return entry["name"] + "(" + ",".join(canonical(p) for p in entry["inputs"]) + ")"


def selector(sig):
    return int.from_bytes(keccak(sig.encode())[:4], "big")


@pytest.fixture(scope="module")
def abis():
    lock = read(HERE, "..", "compiler.lock")
    pinned = re.search(r"^vyper==([0-9.]+)", lock, re.M).group(1)
    version = subprocess.run(["vyper", "--version"], capture_output=True, text=True,
                             check=True).stdout.strip()
    assert version.startswith(pinned + "+"), f"vyper {version}, compiler.lock pins {pinned}"
    out = {}
    for name in set(SERVED.values()):
        done = subprocess.run(["vyper", "-p", SRC, "-f", "abi", os.path.join(SRC, name + ".vy")],
                              capture_output=True, text=True, check=True)
        abi = json.loads(done.stdout)
        out[name] = {
            "functions": {signature(e): e for e in abi if e["type"] == "function"},
            "events": {signature(e): e for e in abi if e["type"] == "event"},
            "fallback": [e for e in abi if e["type"] == "fallback"],
        }
    return out


def contract_aliases(source):
    """`use Contract::{Escrow as E, ...}` lines: alias to slot."""
    out = {}
    for group in re.findall(r"use Contract::\{([^}]*)\}", source):
        for slot, alias in re.findall(r"(\w+) as (\w+)", group):
            out[alias] = slot
    return out


def string_consts(source):
    """`pub const NAME: &str = "...";`, a trailing backslash joining lines."""
    out = {}
    for name, body in re.findall(r'pub const (\w+): &str =\s*"((?:[^"\\]|\\.)*)";', source, re.S):
        out[name] = re.sub(r"\\\n\s*", "", body)
    return out


def split_params(inner):
    out, depth, cur = [], 0, ""
    for c in inner:
        if c == "," and depth == 0:
            out.append(cur)
            cur = ""
            continue
        depth += {"(": 1, ")": -1}.get(c, 0)
        cur += c
    return out + [cur] if cur else out


def kinds():
    source = read(PROTO, "kinds.rs")
    work = read(PROTO, "kinds_work.rs")
    alias = contract_aliases(source + work)
    tuples = string_consts(read(PROTO, "tuples.rs"))
    short = {"T": tuples["ORDER_TERMS_TUPLE"], "V": tuples["VOUCHER_TUPLE"],
             "L": tuples["LISTING_TUPLE"], "M": tuples["STATEMENT_TUPLE"],
             "G": tuples["REGISTRATION_TUPLE"], "P": tuples["POSTURE_TUPLE"]}
    table = source[source.index("const FIRST"):] + work[work.index("const WORK"):]
    heads = list(re.finditer(r"\bk\(\s*(\d+),\s*(\w+),", table))
    out = []
    for head, after in zip(heads, heads[1:] + [None]):
        kid, a = head.groups()
        calls = table[head.end():after.start() if after else len(table)]
        for sig, sel in re.findall(r'\("([^"]+)",\s*0x([0-9a-fA-F]+)\)', calls):
            name, inner = sig[:-1].split("(", 1)
            params = []
            for p in split_params(inner):
                base = p.rstrip("[]")
                params.append(short.get(base, base) + p[len(base):])
            out.append((int(kid), alias[a], sig, name + "(" + ",".join(params) + ")", int(sel, 16)))
    count = int(re.search(r"pub const KINDS: \[Kind; (\d+)\]", source).group(1))
    assert len({k[0] for k in out}) == count, "every kind parsed"
    return out


def views():
    source = read(PROTO, "views.rs")
    alias = contract_aliases(source)
    rows = re.findall(r'v\((\d+),\s*(\w+),\s*"([^"]+)",\s*0x([0-9a-fA-F]+),\s*&\[([^\]]*)\]\)',
                      source)
    count = int(re.search(r"pub const VIEWS: \[View; (\d+)\]", source).group(1))
    assert len(rows) == count, "every view parsed"
    return [(int(i), alias[a], sig, int(sel, 16), [x.strip() for x in args.split(",") if x.strip()])
            for i, a, sig, sel, args in rows]


def events():
    market = os.path.join(PROTO, "market")
    source = read(market, "topics_bond.rs") + read(market, "topics.rs")
    sigs = string_consts(source)
    topics = {name: bytes(int(b, 16) for b in re.findall(r"0x([0-9a-fA-F]{2})", body))
              for name, body in re.findall(r"pub const (\w+)_TOPIC: \[u8; 32\] = \[(.*?)\];",
                                           source, re.S)}
    table = source[source.index("pub const SIGNATURES"):]
    rows = re.findall(r"\((\w+),\s*(\w+)_TOPIC,\s*&\[([\d,\s]*)\]\)", table)
    count = int(re.search(r"pub const SIGNATURES: \[\(.*?\); (\d+)\]", source).group(1))
    assert len(rows) == count, "every event parsed"
    readers = {}
    for f, contract in DECODERS.items():
        for name in set(re.findall(r"\b(\w+)_TOPIC\b", read(market, f))):
            assert name not in readers, f"{name} read by two decoders"
            readers[name] = contract
    out = []
    for name, topic_name, indexed in rows:
        assert name == topic_name and name in readers, name
        positions = [int(i) for i in indexed.replace(" ", "").split(",") if i]
        out.append((name, readers[name], sigs[name], topics[name], positions))
    return out


def test_every_config_slot_is_served_here_or_has_no_source():
    enum = read(USERLAND, "nonos_nox_config", "src", "contract.rs")
    body = re.search(r"pub enum Contract \{(.*?)\}", enum, re.S).group(1)
    slots = set(re.findall(r"(\w+),", body))
    groups = [set(SERVED), NO_SOURCE, set(EXEMPT)]
    assert slots == set().union(*groups) and sum(map(len, groups)) == len(slots)


def test_every_kind_is_a_call_its_contract_has(abis):
    rows = kinds()
    checked = 0
    for kid, slot, sig, full, sel in rows:
        assert sel == selector(full), f"kind {kid} {sig}: selector is not its signature's"
        if slot in NO_SOURCE or slot in EXEMPT or kid in LISTING_BOND_KINDS:
            continue
        fns = abis[SERVED[slot]]["functions"]
        if full in DISPATCHED:
            contract, twin = DISPATCHED[full]
            assert contract == SERVED[slot] and twin in fns, f"kind {kid} {sig}: no twin {twin}"
            assert fns[twin]["stateMutability"] == "nonpayable", f"kind {kid} {sig}"
            assert [f["stateMutability"] for f in abis[contract]["fallback"]] == ["nonpayable"]
            checked += 1
            continue
        assert full in fns, f"kind {kid} {sig}: {SERVED[slot]} has no {full}"
        assert fns[full]["stateMutability"] in ("nonpayable", "payable"), f"kind {kid} {sig}"
        checked += 1
    assert checked >= 57, "the work, escrow, proof bounty, registry and anchor calls are checked"


def test_every_view_is_a_view_its_contract_has(abis):
    checked = 0
    for vid, slot, sig, sel, args in views():
        assert sel == selector(sig), f"view {vid} {sig}: selector is not its signature's"
        if slot in NO_SOURCE or slot in EXEMPT or vid in LISTING_BOND_VIEWS:
            continue
        fns = abis[SERVED[slot]]["functions"]
        assert sig in fns, f"view {vid}: {SERVED[slot]} has no {sig}"
        f = fns[sig]
        assert f["stateMutability"] in ("view", "pure"), f"view {vid} {sig} changes state"
        types = [canonical(p) for p in f["inputs"]]
        assert len(types) == len(args), f"view {vid} {sig}"
        for form, t in zip(args, types):
            assert t in FORMS[form], f"view {vid} {sig}: a {t} read as {form}"
        checked += 1
    assert checked >= 25, "the work, escrow, registry and anchor views are checked"


def test_every_market_event_is_an_event_its_contract_emits(abis):
    checked = 0
    for name, contract, sig, topic, indexed in events():
        assert topic == keccak(sig.encode()), f"{name}: topic0 is not its signature's"
        if contract is None:
            continue
        evs = abis[contract]["events"]
        assert sig in evs, f"{name}: {contract} emits no {sig}"
        flags = [i for i, p in enumerate(evs[sig]["inputs"]) if p["indexed"]]
        assert flags == indexed, f"{name}: {contract} indexes {flags}, the OS reads {indexed}"
        checked += 1
    assert checked == 18, "the settlement's, jury's, bond's and proof bounty's eighteen"


def test_the_escrows_delivered_log_is_what_settle_reads(abis):
    """settle_proto/src/delivered_log.rs reads Delivered(bytes32,bytes32)
    with orderId its one indexed topic and the key its one data word."""
    source = read(PROTO, "delivered_log.rs")
    sig = string_consts(source)["DELIVERED"]
    topic = bytes(int(b, 16) for b in re.findall(
        r"0x([0-9a-fA-F]{2})", re.search(r"DELIVERED_TOPIC: \[u8; 32\] = \[(.*?)\];", source, re.S).group(1)))
    assert topic == keccak(sig.encode())
    ev = abis["NoxChunkEscrow"]["events"][sig]
    assert [p["indexed"] for p in ev["inputs"]] == [True, False]


def test_the_registrys_logs_are_what_settle_reads(abis):
    """settle_proto/src/registry_log.rs reads Published with listing id,
    release id and bond id as topics 1 to 3 and the release hash and URI as
    data, and Withdrawn with listing id and release id as topics and no
    data; registry_topics.rs pins each topic0."""
    source = read(PROTO, "registry_topics.rs")
    sigs = string_consts(source)
    evs = abis["NoxListingRegistry"]["events"]
    for name, indexed in (("PUBLISHED", [True, True, False, True, False]),
                          ("WITHDRAWN", [True, True])):
        body = re.search(name + r"_TOPIC: \[u8; 32\] = \[(.*?)\];", source, re.S).group(1)
        topic = bytes(int(b, 16) for b in re.findall(r"0x([0-9a-fA-F]{2})", body))
        assert topic == keccak(sigs[name].encode()), name
        assert sigs[name] in evs, f"NoxListingRegistry emits no {sigs[name]}"
        assert [p["indexed"] for p in evs[sigs[name]]["inputs"]] == indexed, name
    assert len(evs) == 2


def test_the_landed_views_answer_the_words_the_wallet_reads(abis):
    """capsule_wallet_nonos intent/landed.rs: releaseOf answers releaseHash,
    bondId, publishedAt and withdrawn, four static words; anchoredAt one
    uint64."""
    source = read(USERLAND, "capsule_wallet_nonos", "src", "wallet", "intent", "landed.rs")
    assert "releaseHash, bondId, publishedAt, withdrawn" in re.sub(r"\s+", " ", source)
    assert "anchoredAt: one uint64" in source
    out = abis["NoxListingRegistry"]["functions"]["releaseOf(bytes32,bytes32)"]["outputs"]
    assert [canonical(c) for c in out[0]["components"]] == ["bytes32", "bytes32", "uint64", "bool"]
    out = abis["NoxProofAnchor"]["functions"]["anchoredAt(bytes32,uint8,bytes32)"]["outputs"]
    assert [canonical(o) for o in out] == ["uint64"]


def test_the_listing_bonds_entries_are_not_the_machine_bonds(abis):
    fns = abis["NoxMachineBond"]["functions"]
    sels = {selector(s) for s in fns}
    rows = [k for k in kinds() if k[0] in LISTING_BOND_KINDS]
    assert {k[0] for k in rows} == LISTING_BOND_KINDS
    for kid, slot, sig, full, sel in rows:
        assert slot == "PublisherBond" and sel not in sels, f"kind {kid} {sig}"
    rows = [v for v in views() if v[0] in LISTING_BOND_VIEWS]
    assert {v[0] for v in rows} == LISTING_BOND_VIEWS
    for vid, slot, sig, sel, _ in rows:
        assert slot == "PublisherBond" and sel not in sels, f"view {vid} {sig}"

