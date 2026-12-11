#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The generated parts of the package, from the compiled contracts: each
contract ABI (nox/package/abi/<C>.json), and its storage layout
(nox/package/layout/<C>.json) as label, slot, offset and type name, with
the AST ids of the compiler left out so an unrelated edit does not move it.
With --check, nothing is written and any difference fails."""

import json
import subprocess
import sys
from pathlib import Path

CONTRACTS = ["NoxMachineBond", "NoxWorkSettlement", "NoxJury", "NoxReleaseRegistry", "NoxProofBounty"]
HERE = Path(__file__).resolve().parent.parent
PACKAGE = HERE.parent


def inspect(contract, what):
    out = subprocess.run(["forge", "inspect", contract, what, "--json"], cwd=HERE,
                         check=True, capture_output=True, text=True).stdout
    return json.loads(out)


def layout(contract):
    raw = inspect(contract, "storageLayout")
    types = raw.get("types") or {}
    name = lambda t: types.get(t, {}).get("label", t)
    return [{"label": s["label"], "slot": int(s["slot"]), "offset": s["offset"],
             "type": name(s["type"])} for s in raw["storage"]]


def wanted():
    files = {}
    for c in CONTRACTS:
        files[PACKAGE / "abi" / f"{c}.json"] = inspect(c, "abi")
        files[PACKAGE / "layout" / f"{c}.json"] = layout(c)
    return {p: json.dumps(v, indent=2, sort_keys=True) + "\n" for p, v in files.items()}


def main():
    check = "--check" in sys.argv[1:]
    stale = []
    for path, text in wanted().items():
        if check:
            if not path.exists() or path.read_text() != text:
                stale.append(str(path.relative_to(PACKAGE)))
            continue
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    if stale:
        sys.exit("export: out of date, run tools/export.py: " + ", ".join(stale))


if __name__ == "__main__":
    main()
