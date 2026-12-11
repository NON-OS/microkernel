#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Every test a spec page names as evidence must exist under test/.

INVARIANTS.md, THREAT-MODEL.md, ECONOMICS.md and DEPLOY.md cite tests by name; a rename or a
deletion that leaves a page naming a test nobody runs fails here.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PAGES = ["spec/INVARIANTS.md", "spec/THREAT-MODEL.md", "spec/THREAT-MODEL-FUNDS.md", "spec/ECONOMICS.md", "spec/DEPLOY.md"]
NAMED = re.compile(r"`((?:test|testFuzz|check|invariant)_\w+)`")
DEFINED = re.compile(r"function ((?:test|testFuzz|check|invariant)_\w+)\(")


def main() -> int:
    defined = set()
    for path in (ROOT / "test").rglob("*.sol"):
        defined.update(DEFINED.findall(path.read_text()))
    missing = []
    named = 0
    for page in PAGES:
        for name in NAMED.findall((ROOT / page).read_text()):
            named += 1
            if name not in defined:
                missing.append(f"{page}: {name}")
    for line in missing:
        print(f"named test not found: {line}", file=sys.stderr)
    if missing:
        return 1
    print(f"named tests: {named} citations, all defined")
    return 0


if __name__ == "__main__":
    sys.exit(main())
