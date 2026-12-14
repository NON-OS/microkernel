#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Mutation run over one Vyper source: each mutant must fail a test.

Every code line of SRC (not a comment, docstring, decorator or the
pragma) is mutated one change at a time:
- a comparison flipped: < and <=, > and >=, == and !=, each to the other;
- + and - swapped, and // turned into *;
- an integer literal raised by one;
- `and` and `or` swapped, and a `not ` dropped.
Each mutant is written in place and every contract named by --compile
(each that imports SRC; the folder of SRC on the search path) is
compiled without metadata, which hashes the
sources. A mutant that does not compile is counted invalid; one whose
bytecode equals the unmutated bytecode for every contract (dead code)
is counted equivalent; neither counts as caught. Every other mutant
runs the test files, one pytest process each, until one fails. The
source is put back after every mutant, and on any exit.

Usage (from nox/vyper):
  tools/mutate.py --src src/fee_split.vy \
      --compile src/NoxWorkSettlement.vy src/NoxChunkEscrow.vy \
      --tests tests/test_fee_split.py tests/test_ledger.py [--lines A-B] [--out FILE]
Prints one line per mutant and a total; exit 1 if any mutant survives."""

import argparse
import os
import re
import subprocess
import sys

CMP = [("<=", "<"), (">=", ">"), ("==", "!="), ("!=", "=="), ("<", "<="), (">", ">=")]
TOKEN = re.compile(r"<=|>=|==|!=|<|>|//|\+=|-=|\+|-|\band\b|\bor\b|\bnot |\b\d+\b")


def code_lines(text):
    """Line numbers (1-based) that hold code: no comment, docstring, pragma
    or decorator line, and no line inside a triple-quoted string."""
    out, inside = [], False
    for i, line in enumerate(text.splitlines(), 1):
        s = line.strip()
        quotes = s.count('"""')
        if inside:
            inside = quotes % 2 == 0
            continue
        if quotes % 2 == 1:
            inside = True
            continue
        if not s or s.startswith("#") or s.startswith("@") or quotes:
            continue
        out.append(i)
    return out


def swaps(tok):
    """The replacements of one token."""
    if tok in ("<", "<=", ">", ">=", "==", "!="):
        return [b for a, b in CMP if a == tok]
    table = {"+": ["-"], "-": ["+"], "+=": ["-="], "-=": ["+="], "//": ["*"],
             "and": ["or"], "or": ["and"], "not ": [""]}
    if tok in table:
        return table[tok]
    if tok.isdigit():
        return [str(int(tok) + 1)]
    return []


def mutants(text, lines):
    src = text.splitlines(keepends=True)
    for n in lines:
        line = src[n - 1]
        code = line.split("#", 1)[0]
        for m in TOKEN.finditer(code):
            if code[: m.start()].count('"') % 2 or code[: m.start()].count("'") % 2:
                continue
            # The return arrow "->" is syntax, not an operator.
            if code[m.start():m.end() + 1] == "->" or code[m.start() - 1:m.end()] == "->":
                continue
            for new in swaps(m.group()):
                mutated = line[: m.start()] + new + line[m.end():]
                yield n, f"{m.group().strip()} -> {new.strip() or '(dropped)'}", \
                    "".join(src[: n - 1] + [mutated] + src[n:])


def bytecode(path, search=()):
    """The creation bytecode of PATH without the metadata (which hashes
    the sources), or None when it does not compile."""
    try:
        p = subprocess.run([sys.executable, "-m", "vyper", "--no-bytecode-metadata", "-f", "bytecode",
                            *[x for d in search for x in ("-p", d)], path],
                           capture_output=True, text=True, timeout=300)
    except subprocess.TimeoutExpired:
        return None
    return p.stdout.strip() if p.returncode == 0 else None


def run(cmd, timeout):
    try:
        return subprocess.run(cmd, capture_output=True, timeout=timeout).returncode
    except subprocess.TimeoutExpired:
        return -1


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--src", required=True)
    ap.add_argument("--compile", nargs="+", required=True)
    ap.add_argument("--tests", nargs="+", required=True)
    ap.add_argument("--lines", default="")
    ap.add_argument("--timeout", type=int, default=1800)
    ap.add_argument("--out", default="")
    a = ap.parse_args()
    original = open(a.src).read()
    lines = code_lines(original)
    if a.lines:
        lo, hi = (int(x) for x in a.lines.split("-"))
        lines = [n for n in lines if lo <= n <= hi]
    search = [os.path.dirname(os.path.abspath(a.src)) or "."]
    base = [bytecode(c, search) for c in a.compile]
    if None in base:
        sys.exit(f"mutate: {a.compile} does not compile unmutated")
    counts = {"caught": 0, "survived": 0, "invalid": 0, "equivalent": 0}
    report = []
    try:
        for n, what, text in mutants(original, lines):
            open(a.src, "w").write(text)
            code = [bytecode(c, search) for c in a.compile]
            if None in code:
                verdict = "invalid"
            elif code == base:
                verdict = "equivalent"
            else:
                verdict = "survived"
                for t in a.tests:
                    rc = run([sys.executable, "-m", "pytest", "-x", "-q", "-p", "no:cacheprovider", t], a.timeout)
                    if rc not in (0, 5):
                        verdict = "caught"
                        break
            counts[verdict] += 1
            row = f"{a.src}:{n}: {what}: {verdict}"
            report.append(row)
            print(row, flush=True)
    finally:
        open(a.src, "w").write(original)
    total = sum(counts.values())
    valid = counts["caught"] + counts["survived"]
    summary = (f"mutate: {a.src}: {total} mutants, {counts['invalid']} invalid, "
               f"{counts['equivalent']} equivalent (same bytecode), "
               f"{counts['caught']} of {valid} caught")
    print(summary)
    if a.out:
        open(a.out, "w").write("\n".join(report + [summary]) + "\n")
    return 1 if counts["survived"] else 0


if __name__ == "__main__":
    sys.exit(main())
