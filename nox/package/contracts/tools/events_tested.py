#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Every log has a test.

Each event declared under src/ must be emitted under src/ (`emit Name(` or
`emit Lib.Name(`), and each one emitted must be checked by a test under
test/: either expected (`emit Name(` or `emit Lib.Name(` after
vm.expectEmit) or matched in recorded logs by its selector
(`Name.selector`). The OS decodes some of these logs, and the bounty-id
bug fixed was a log no test read.

Usage: events_tested.py [ROOT], ROOT defaulting to the package.
"""
import pathlib
import re
import sys

DECLARED = re.compile(r"\bevent\s+(\w+)\s*\(")


def read(root: pathlib.Path, sub: str) -> str:
    return "\n".join(
        "\n".join(line.split("//", 1)[0] for line in p.read_text().splitlines())
        for p in sorted((root / sub).rglob("*.sol"))
    )


def main() -> int:
    root = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else (
        pathlib.Path(__file__).resolve().parent.parent)
    src, test = read(root, "src"), read(root, "test")
    names = sorted(set(DECLARED.findall(src)))
    bad = []
    for name in names:
        if not re.search(rf"\bemit\s+(\w+\.)?{name}\s*\(", src):
            bad.append(f"{name}: declared under src/ but never emitted")
        elif not re.search(rf"\bemit\s+(\w+\.)?{name}\s*\(|\b{name}\.selector\b", test):
            bad.append(f"{name}: emitted under src/ but no test checks it")
    for line in bad:
        print(line)
    if bad:
        return 1
    print(f"events tested: all {len(names)} checked by a test")
    return 0


if __name__ == "__main__":
    sys.exit(main())
