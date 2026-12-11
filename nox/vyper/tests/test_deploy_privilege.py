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
         "token": "NoxToken", "migrator": "NoxMigrator"}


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


def test_every_paired_function_refuses_an_ordinary_account():
    from test_nox_deploy import deploy
    k = deploy()
    deployed = {"bond": k.b, "settlement": k.s, "jury": k.jury, "registry": k.reg}
    surface, _ = lean()
    stranger = boa.env.generate_address("stranger")
    paired = [(c, n) for c, n, g in surface if g.startswith("paired")]
    assert len(paired) == 7
    reason = {"bond": "not locker", "jury": "not settlement", "settlement": "not jury",
              "registry": "not jury"}
    for c, n in paired:
        why = "not slasher" if n == "slashFor" else reason[c]
        with boa.env.prank(stranger), boa.reverts(why):
            getattr(deployed[c], n)(*args(NAMES[c], n))


def test_the_jury_cannot_slash():
    """The jury delivers verdicts; the settlement or registry that receives
    one slashes. The bond refuses the jury itself."""
    from test_nox_deploy import deploy
    k = deploy()
    with boa.env.prank(k.jury.address), boa.reverts("not slasher"):
        k.b.slashFor(b"\x01" * 32, k.treasury)
