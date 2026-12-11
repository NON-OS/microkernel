#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
#
# Proof format 8 constants in Lean (formal/Formal/Stark/Soundness.lean,
# `format8`, `format8Caps`) against the one file that defines them,
# spec/format8/params.txt of NON-OS/STARKs. Exits 1 on any difference.
#   python3 -I formal/scripts/check_format8.py <params.txt>
# With no params.txt at that path (a revision older than format 8), prints
# SKIPPED and exits 0: there is nothing at that revision to hold them to.

import os
import re
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
LEAN = os.path.join(ROOT, "formal", "Formal", "Stark", "Soundness.lean")


def num(expr):
    """A natural-number expression of digits, spaces, +, -, * and ^."""
    if not re.fullmatch(r"[0-9 +\-*^()]+", expr):
        raise ValueError("not a plain number expression: %r" % expr)
    total = 0
    for sign, term in re.findall(r"([+-]?)\s*([0-9 *^()]+)", expr.replace(" ", "")):
        value = 1
        for factor in term.split("*"):
            if "^" in factor:
                b, e = factor.split("^")
                value *= int(b) ** int(e)
            else:
                value *= int(factor)
        total += -value if sign == "-" else value
    return total


def lean_values():
    text = open(LEAN, encoding="utf-8").read()
    gold = num(re.search(r"def goldilocks : Nat := ([^\n]+)", text).group(1))
    block = re.search(r"def format8 : Params :=\s*\{(.*?)\}", text, re.S).group(1)
    fields = {k: v.strip() for k, v in re.findall(r"(\w+) := ([^,}]+)", block)}
    vals = {k: (gold if v == "goldilocks" else num(v)) for k, v in fields.items()}
    caps = re.search(r"def format8Caps : Rounds := ⟨([^⟩]+)⟩", text).group(1)
    layers, c, d, n = (num(x) for x in caps.split(","))
    return vals, {"layers": layers, "C": c, "d": d, "n": n}


def main():
    path = sys.argv[1]
    if not os.path.exists(path):
        print("SKIPPED: pinned STARKs revision has no format 8 constants (%s)" % path)
        return 0
    spec = {}
    for line in open(path, encoding="utf-8"):
        line = line.split("#", 1)[0].strip()
        if line:
            k, v = (x.strip() for x in line.split("=", 1))
            spec[k] = int(v)
    v, caps = lean_values()
    log_n = spec["max_log_domain"]
    b, fold = spec["log_blowup"], spec["fold_log"]
    # stark8/src/fri/mod.rs: the number of folds at the largest domain
    layers = min(-(-(log_n - b - spec["final_log"]) // fold), (log_n - b) // fold)
    want = [
        ("modulus", spec["modulus"], v["p"]),
        ("ext_degree", spec["ext_degree"], v["k"]),
        ("log_blowup", b, v["b"]),
        ("fold radix", 2 ** fold, v["r"]),
        ("queries", spec["queries"], v["q"]),
        ("query_grind", spec["query_grind"], v["gQ"]),
        ("commit_grind", spec["commit_grind"], v["gFold"]),
        ("deep_grind", spec["deep_grind"], v["gDeep"]),
        ("johnson_m", spec["johnson_m"], v["m"]),
        ("max domain", 2 ** log_n, v["N"]),
        ("folds", layers, caps["layers"]),
        ("max_constraints", spec["max_constraints"], caps["C"]),
        ("max_degree", spec["max_degree"], caps["d"]),
        ("max rows", 2 ** spec["max_log_rows"], caps["n"]),
    ]
    bad = [(k, a, b) for k, a, b in want if a != b]
    for k, a, b in bad:
        print("check_format8: %s is %d in params.txt and %d in Lean" % (k, a, b))
    if bad:
        return 1
    print("check_format8: %d constants agree" % len(want))
    return 0


if __name__ == "__main__":
    sys.exit(main())
