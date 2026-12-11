# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""formal/Formal/Nox/Deploy.lean tables held to the compiled code. Its
surface names exactly each contract state-changing ABI functions, no
more and no fewer; every function it marks paired refuses an ordinary
account on the deployed set; and every call it lists starts in a function
the ABI of the caller has and reaches one the ABI of the callee has."""

import json
import os
import re
import subprocess

import boa
import pytest

from conftest import SRC

LEAN = os.path.join(os.path.dirname(__file__), "..", "..", "..", "formal", "Formal", "Nox",
                    "Deploy.lean")
NAMES = {"openings": "NoxV4Openings", "verifier": "NoxV4Verifier",
         "quoteCheck": "NoxQuoteCheck", "bond": "NoxMachineBond",
         "settlement": "NoxWorkSettlement", "jury": "NoxJury", "registry": "NoxReleaseRegistry",
         "proofBounty": "NoxProofBounty", "forwarder": "NoxDepositForwarder",
         "escrow": "NoxChunkEscrow", "listings": "NoxListingRegistry", "anchor": "NoxProofAnchor",
         "tpmChallenge": "NoxTpmChallenge"}


def lean():
    with open(LEAN) as f:
        text = f.read()
    surface = [(c, n, g.strip()) for c, n, g in
               re.findall(r"⟨(\w+), \"(\w+)\", (open_|paired \[[^\]]*\])⟩", text)]
    edges = re.findall(r"⟨(\w+), \"(\w+)\", (\w+), \"(\w+)\"⟩", text)
    return surface, edges


def abi(contract):
    out = subprocess.run(["vyper", "-p", SRC, "-f", "abi", os.path.join(SRC, contract + ".vy")],
                         capture_output=True, text=True, check=True).stdout
    return json.loads(out)


def changing(contract):
    return {f["name"] for f in abi(contract)
            if f.get("type") == "function" and f.get("stateMutability") in ("nonpayable", "payable")}


def test_the_surface_is_each_abi_exactly():
    surface, _ = lean()
    for key, contract in NAMES.items():
        assert {n for c, n, _ in surface if c == key} == changing(contract), contract


def test_every_edge_joins_real_functions():
    _, edges = lean()
    assert edges
    for caller, origin, callee, fn in edges:
        assert origin in changing(NAMES[caller]) and fn in changing(NAMES[callee])


def zero(t):
    if t.endswith("]"):
        return []
    if t.startswith("tuple"):
        return None
    return {"address": "0x" + "00" * 19 + "01", "bool": False}.get(
        t, b"\x00" * int(t[5:]) if t.startswith("bytes") and t != "bytes" else
        (b"" if t in ("bytes", "string") else 0))


def args(contract, name):
    f = next(f for f in abi(contract) if f.get("name") == name)
    def fill(i):
        if i["type"] == "tuple":
            return tuple(fill(c) for c in i["components"])
        if i["type"].startswith("tuple") and i["type"].endswith("]"):
            return []
        return zero(i["type"])
    return [fill(i) for i in f["inputs"]]


def deployed_set():
    """The thirteen contracts as the deploy plan deploys them, by Lean name."""
    from conftest import load
    from test_deploy_plan import config, send
    import deploy_plan
    p = deploy_plan.plan(config(load("token.vy", 0)))
    send(p)
    at = {tx["contract"]: tx["address"] for tx in p["transactions"]}
    return {key: deploy_plan._at(name, at[name]) for key, name in NAMES.items()}


REASON = {"bond": "not locker", "jury": "not settlement", "settlement": "not jury",
          "registry": "not jury", "proofBounty": "not jury", "forwarder": "not escrow",
          "tpmChallenge": "not jury"}


def reason(c, n):
    """The refusal of a paired gate: the jury seats (review J1) say "not
    jury", the slash gate "not slasher", the rest the contract default."""
    if n == "slashFor":
        return "not slasher"
    if c == "bond" and n in ("seat", "unseat"):
        return "not jury"
    return REASON[c]


def test_every_paired_function_refuses_an_ordinary_account():
    deployed = deployed_set()
    surface, _ = lean()
    stranger = boa.env.generate_address("stranger")
    paired = [(c, n) for c, n, g in surface if g.startswith("paired")]
    assert len(paired) == 12
    for c, n in paired:
        why = reason(c, n)
        with boa.env.prank(stranger), boa.reverts(why):
            getattr(deployed[c], n)(*args(NAMES[c], n))


def test_each_gate_refuses_the_contracts_lean_leaves_out():
    """On the deployed set, each paired gate refuses every contract of the
    set that Deploy.lean does not name in it."""
    d = deployed_set()
    surface, _ = lean()
    for c, n, g in surface:
        if not g.startswith("paired"):
            continue
        named = set(g[len("paired ["):-1].replace(" ", "").split(","))
        why = reason(c, n)
        for key in NAMES.keys() - named - {c}:
            with boa.env.prank(d[key].address), boa.reverts(why):
                getattr(d[c], n)(*args(NAMES[c], n))


def test_the_jury_cannot_slash():
    """The jury delivers verdicts; the settlement or registry that receives
    one slashes. The bond refuses the jury itself."""
    from test_nox_deploy import deploy
    k = deploy()
    with boa.env.prank(k.jury.address), boa.reverts("not slasher"):
        k.b.slashFor(b"\x01" * 32, boa.env.generate_address("prover"))
