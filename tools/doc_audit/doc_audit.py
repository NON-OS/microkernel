#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Where the tree documentation and module size fall short, per area.

  tools/doc_audit/doc_audit.py [--area NAME] [--list] [--summary]

An area is a top-level directory (src, userland, tools, verification, and
the rest). For each, it counts the tracked files that fall short:

  no-readme   a directory with a Cargo.toml and no README.md beside it
  long        a .rs file over LONG lines
  no-header   a .rs file with no //! or /*! module comment before its first item
  banned      a README.md or docs/ page whose prose holds what
              docs/contributing/writing-documentation.md keeps out: we,
              TODO, a home path (~/), or an em dash. Code spans and code
              blocks are not read, nor the guide itself, which quotes them.

A crate inside a generated family passes no-readme on the README of the family:
a directory that holds a tracked README.md and a tracked `.generated`
marker naming the tracked script that writes the family. It still fails
no-header on any .rs without a module comment. See README.md beside this
file.

Vendored and upstream sources are not counted. --list prints every file
behind each count; --summary prints one line, for nonos-ci/local-checks.sh. It
reports and never fails.
"""

import argparse
import re
import subprocess
import sys
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
LONG = 200
SKIP = ("vendor/", "third_party/", "upstream-src/", "/target/", "capsule_std_tests/src/")
BANNED = re.compile(r"\b[Ww]e\b|\bTODO\b|\u2014|~/")
FENCE = re.compile(r"^(```|~~~).*?^\1", re.S | re.M)
INDENTED = re.compile(r"(?:^\n)((?:(?: {4}|\t).*\n|\n)+)", re.M)
SPAN = re.compile(r"`[^`\n]*`")
# The page that states the rule quotes what it keeps out.
RULE_PAGE = "docs/contributing/writing-documentation.md"


def prose(text):
    """The text a reader takes as prose: fenced and indented code blocks and
    code spans removed."""
    return SPAN.sub("", INDENTED.sub("\n", FENCE.sub("", text)))


KINDS = ("no-readme", "long", "no-header", "banned")


def tracked():
    out = subprocess.run(["git", "ls-files"], cwd=ROOT, capture_output=True, text=True, check=True)
    return [p for p in out.stdout.splitlines() if not any(s in "/" + p for s in SKIP)]


def area(path):
    return path.split("/", 1)[0] if "/" in path else "."


def has_header(text):
    """Whether a //! comment comes before the first line that is code."""
    for line in text.splitlines():
        s = line.strip()
        if s.startswith("//!") or s.startswith("/*!") or s.startswith("#![doc"):
            return True
        if not s or s.startswith("//") or s.startswith("/*") or s.startswith("*") or s.startswith("#!["):
            continue
        return False
    return False


MARKER = ".generated"


def family_root(d, present, root=ROOT, everything=None):
    """The generated family a directory belongs to, or None. A family root
    holds a tracked README.md and a tracked `.generated` marker whose one line
    names a tracked generator script under tools/. A marker that names a
    missing, untracked or non-script file, or sits without a README, makes
    no family."""
    parts = d.rstrip("/").split("/") if d.rstrip("/") else []
    for i in range(len(parts), 0, -1):
        base = "/".join(parts[:i]) + "/"
        if base + MARKER not in present or base + "README.md" not in present:
            continue
        try:
            named = (root / (base + MARKER)).read_text().strip()
        except OSError:
            continue
        if named in (everything if everything is not None else present) and named.startswith("tools/") and named.endswith((".py", ".sh")):
            return base.rstrip("/")
    return None


def findings(files, root=ROOT, everything=None):
    """`everything` is every tracked path, for the generator a marker names,
    which may sit outside the files audited (default: those files)."""
    found = defaultdict(list)
    present = set(files)
    everything = set(everything) if everything is not None else present
    for p in files:
        if p.endswith("/Cargo.toml") or p == "Cargo.toml":
            d = p[: -len("Cargo.toml")]
            if d + "README.md" not in present and family_root(d, present, root, everything) is None:
                found["no-readme"].append(d.rstrip("/") or ".")
        elif p.endswith(".rs"):
            try:
                text = (root / p).read_text(errors="replace")
            except OSError:
                continue
            if text.count("\n") > LONG:
                found["long"].append(p)
            if not has_header(text):
                found["no-header"].append(p)
        elif p != RULE_PAGE and (p.endswith("README.md") or (p.startswith("docs/") and p.endswith(".md"))):
            try:
                text = (root / p).read_text(errors="replace")
            except OSError:
                continue
            if BANNED.search(prose(text)):
                found["banned"].append(p)
    return found


def main(argv):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--area")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--summary", action="store_true")
    args = ap.parse_args(argv)
    every = tracked()
    files = [p for p in every if not args.area or area(p) == args.area]
    found = findings(files, everything=every)
    if args.summary:
        print("doc-audit: " + ", ".join(f"{len(found[k])} {k}" for k in KINDS) + " (tools/doc_audit/doc_audit.py)")
        return 0
    per = defaultdict(Counter)
    for kind, paths in found.items():
        for p in paths:
            per[area(p)][kind] += 1
    print(f"{'area':<16}" + "".join(f"{k:>11}" for k in KINDS))
    for a in sorted(per):
        print(f"{a:<16}" + "".join(f"{per[a][k]:>11}" for k in KINDS))
    print(f"{'all':<16}" + "".join(f"{len(found[k]):>11}" for k in KINDS))
    if args.list:
        for kind in KINDS:
            for p in sorted(found[kind]):
                print(f"{kind}\t{p}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
