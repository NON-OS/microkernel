#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Re-tiers the functions of an already measured image against the proof trees
# as they stand now. The denominator is the `functions` list of a previous
# scoreboard.json, so it is the image of the commit of that run, not of this tree;
# a fresh image needs scoreboard.py. The numerators use scoreboard.py
# matcher, unchanged. Usage:
#   python3 -I formal/scripts/retier.py [--json formal/scoreboard.json] [--list TIER]

import argparse
import importlib.util
import json
import os
import sys
from collections import Counter, defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("scoreboard", os.path.join(HERE, "scoreboard.py"))
sb = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sb)

TIERS = [("spec", "Refined to a whole-kernel abstract specification"),
         ("formal", "Extracted, tied by a theorem to the formal/ model"),
         ("property", "Extracted, with a property theorem"),
         ("extracted", "Extracted, no property theorem yet"),
         ("tested", "Not extracted; its file is in a test or Kani crate"),
         ("none", "No evidence")]


def tiers_now(rows):
    extracted = sb.extracted_functions()
    wrappers = sb.wrapper_names()
    names = {k: set(v) | set().union(*[wrappers.get(n, set()) for n in v])
             for k, v in extracted.items()}
    closure = sb.import_closure()
    by_module = defaultdict(list)
    for mod, stmt in sb.property_texts():
        by_module[mod].append(stmt)
    prop = {m: "\n".join(v) for m, v in by_module.items()}
    formal = {sb.lean_module(f): open(f, encoding="utf-8").read() for f in sb.formal_files()}

    def hit(ns, blobs):
        homes = set().union(*[sb.DEFINED_IN.get(n, set()) for n in ns])
        return any(homes & closure.get(m, {m}) and sb.names_hit(ns, b) for m, b in blobs.items())
    tested = sb.tested_files()
    out = []
    for r in rows:
        key = (r["file"], r["fn"])
        if key in names:
            t = "formal" if hit(names[key], formal) else (
                "property" if hit(names[key], prop) else "extracted")
        elif r["file"] in tested:
            t = "tested"
        else:
            t = "none"
        out.append(dict(r, tier=t))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--json", default=os.path.join(sb.ROOT, "formal", "scoreboard.json"))
    ap.add_argument("--list", help="print the functions now in this tier")
    a = ap.parse_args()
    old = json.load(open(a.json))
    rows = old["functions"]
    new = tiers_now(rows)
    before, after = Counter(r["tier"] for r in rows), Counter(r["tier"] for r in new)
    n = len(rows)
    print(f"image of commit {old.get('commit') or '?'}: {n} functions")
    print("| Tier | Before | After |")
    print("|---|---:|---:|")
    for key, label in TIERS:
        b, c = before.get(key, 0), after.get(key, 0)
        print(f"| {label} | {b} ({100*b/n:.1f}%) | {c} ({100*c/n:.1f}%) |")
    if a.list:
        for r in new:
            if r["tier"] == a.list:
                print(r["file"], r["fn"])
    return 0


if __name__ == "__main__":
    sys.exit(main())
