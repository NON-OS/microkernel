#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The numbers DEPLOY.md quotes from GAS.md must be GAS.md.

GAS.md is regenerated whenever the bytecode changes; DEPLOY.md quotes its
deployment gas by hand. This fails when a quoted figure (the five
contracts' total, those of each contract, the settlement alone) is not the one
GAS.md now measures, so the owner never plans a deployment on stale gas.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SETTLEMENT = "NoxWorkSettlement"


def deployments():
    g = (ROOT / "spec" / "GAS.md").read_text()
    names = re.findall(r"^## (\w+)", g, re.M)
    gas = [int(x.replace(",", "")) for x in re.findall(r"^Deployment: ([\d,]+) gas", g, re.M)]
    if len(names) != len(gas) or not gas:
        sys.exit("doc numbers: GAS.md has no readable Deployment lines")
    return dict(zip(names, gas))


def main() -> int:
    d = deployments()
    deploy = (ROOT / "spec" / "DEPLOY.md").read_text()
    want = {f"{sum(d.values()):,}": "the total", f"{d[SETTLEMENT]:,}": "the settlement's"}
    want.update({f"{g:,}": name for name, g in d.items()})
    quoted = set(re.findall(r"\b\d{1,3}(?:,\d{3}){2,}\b", deploy))
    bad = [f"{n} ({w})" for n, w in want.items() if n not in deploy]
    stale = sorted(q for q in quoted if q not in want)
    for b in bad:
        print(f"doc numbers: DEPLOY.md does not quote GAS.md's {b}", file=sys.stderr)
    for s in stale:
        print(f"doc numbers: DEPLOY.md quotes {s}, which GAS.md no longer measures", file=sys.stderr)
    if bad or stale:
        return 1
    print(f"doc numbers: DEPLOY.md quotes GAS.md's {len(want)} deployment figures, none stale")
    return 0


if __name__ == "__main__":
    sys.exit(main())
