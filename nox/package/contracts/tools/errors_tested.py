#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""Every refusal has a test.

Each custom error declared under src/ must be raised under src/ (`revert
Name` or `revert Lib.Name`), and each one raised must be expected by a test
under test/ by its selector (`Name.selector`). An error that cannot be
reached is listed in UNREACHABLE with the reason, so the exception is a
visible diff and is refused once it is reachable or tested.

Usage: errors_tested.py [ROOT], ROOT defaulting to the package.
"""
import pathlib
import re
import sys

UNREACHABLE = {
    # RegistryChallenges.challenge: a claim is Open only once its first
    # attester is pushed (RegistryAnchors.attest), and attesters are never
    # removed, so the WrongClaimState check before it always fires first.
    "NoAttesters": "an Open claim always has an attester",
}
DECLARED = re.compile(r"\berror\s+(\w+)\s*\(")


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
        raised = re.search(rf"\brevert\s+(\w+\.)?{name}\b", src)
        expected = re.search(rf"\b{name}\.selector\b", test)
        if not raised:
            bad.append(f"{name}: declared under src/ but never raised")
        elif name in UNREACHABLE:
            if expected:
                bad.append(f"{name}: listed as unreachable but a test expects it")
        elif not expected:
            bad.append(f"{name}: raised under src/ but no test expects its selector")
    for name in sorted(set(UNREACHABLE) - set(names)):
        bad.append(f"{name}: listed as unreachable but not declared")
    for line in bad:
        print(line)
    if bad:
        return 1
    print(f"errors tested: {len(names) - len(UNREACHABLE)} of {len(names)} expected by a "
          f"test, {len(UNREACHABLE)} unreachable ({', '.join(sorted(UNREACHABLE))})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
