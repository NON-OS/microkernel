#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""INVARIANTS.md I4: NOX leaves a contract only through a pull.

Every NoxFlow.send under src/ must sit inside a function named
withdrawCredit or claimPool, and nothing under src/ but lib/NoxFlow.sol may
call transfer, safeTransfer, approve or send value. Each allowed site is
printed, so a new path out is a visible diff.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
ALLOWED = {"withdrawCredit", "claimPool"}
SEND = re.compile(r"\bNoxFlow\.send\(")
BANNED = re.compile(r"\.(safeTransfer|transfer|approve|safeApprove|forceApprove)\(|\{value:")
FUNCTION = re.compile(r"\bfunction\s+(\w+)\s*\(")


def main() -> int:
    bad, sites = [], []
    for path in sorted((ROOT / "src").rglob("*.sol")):
        rel = path.relative_to(ROOT)
        current = None
        for n, line in enumerate(path.read_text().splitlines(), 1):
            code = line.split("//", 1)[0]
            m = FUNCTION.search(code)
            if m:
                current = m.group(1)
            if str(rel) == "src/lib/NoxFlow.sol":
                continue
            if BANNED.search(code):
                bad.append(f"{rel}:{n}: a direct transfer, approval or value send")
            if SEND.search(code):
                sites.append(f"{rel}:{n} in {current}")
                if current not in ALLOWED:
                    bad.append(f"{rel}:{n}: NoxFlow.send in {current}, not a pull")
    for line in sites:
        print(f"pull: {line}")
    for line in bad:
        print(f"pull only: {line}", file=sys.stderr)
    if bad:
        return 1
    print(f"pull only: {len(sites)} sends, each inside {' or '.join(sorted(ALLOWED))}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
