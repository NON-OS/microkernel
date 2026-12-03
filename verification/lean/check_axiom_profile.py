# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version. See <https://www.gnu.org/licenses/>.
"""The axiom closure the Lean checker printed for AxiomProfile.lean, held to
Lean's three standard axioms.

`#print axioms T` prints one record per theorem:

    'T' depends on axioms: [propext, Classical.choice, Quot.sound]
    'T' does not depend on any axioms

Lean quotes the theorem's name, not the axioms; a long list wraps onto
indented lines. The bracketed list is parsed whole and every name in it must
be one of the three. Every theorem the profile names must have exactly one
record, nothing the profile does not name may have one, and any other line
(an error, a warning) fails the check. The corpus root and the CI gate both
run this. It replaces a grep for quoted names, which matched the theorem
names alone, so every axiom passed (NKA-2026-014).

Usage: check_axiom_profile.py AxiomProfile.lean < output
       check_axiom_profile.py --census DECLARED < census output
The second form reads AxiomCensus.lean's output, a record for every theorem
in the built environment: each record must be clean, each name must appear
once, and there must be at least DECLARED records, the number of `theorem`
declarations in the sources, so a census that printed nothing fails.
Exit 0 when the closure is clean, 1 with every problem on stderr otherwise.
"""

import re
import sys

STANDARD = frozenset({"propext", "Classical.choice", "Quot.sound"})

PROFILE_LINE = re.compile(r"^\s*#print\s+axioms\s+(\S+)\s*$")
DEPENDS = re.compile(r"^'(?P<name>.+)' depends on axioms: \[(?P<rest>.*)$")
NONE = re.compile(r"^'(?P<name>.+)' does not depend on any axioms\s*$")


def profiled(profile_text):
    """The theorem names AxiomProfile.lean prints, in order."""
    return [m.group(1) for m in map(PROFILE_LINE.match, profile_text.splitlines()) if m]


def records(output):
    """(records, problems): each record a theorem name and its axiom list."""
    found, problems = [], []
    lines = output.splitlines()
    i = 0
    while i < len(lines):
        line = lines[i]
        i += 1
        if not line.strip():
            continue
        m = NONE.match(line)
        if m:
            found.append((m.group("name"), []))
            continue
        m = DEPENDS.match(line)
        if not m:
            problems.append(f"line not an axiom record: {line!r}")
            continue
        text = m.group("rest")
        while "]" not in text and i < len(lines):
            text += " " + lines[i].strip()
            i += 1
        if not text.rstrip().endswith("]"):
            problems.append(f"axiom list for {m.group('name')} does not close: {text!r}")
            continue
        names = [a.strip() for a in text.rstrip()[:-1].split(",") if a.strip()]
        found.append((m.group("name"), names))
    return found, problems


def check(profile_text, output):
    """Every problem with `output` as the closure of the profile's theorems."""
    want = profiled(profile_text)
    found, problems = records(output)
    if not want:
        problems.append("the profile names no theorem")
    seen = {}
    for name, axioms in found:
        seen[name] = seen.get(name, 0) + 1
        for axiom in axioms:
            if axiom not in STANDARD:
                problems.append(f"{name} depends on {axiom}")
    for name in want:
        if seen.get(name, 0) != 1:
            problems.append(f"{name}: {seen.get(name, 0)} records, expected 1")
    for name in sorted(set(seen) - set(want)):
        problems.append(f"{name} has a record but is not in the profile")
    return problems


def census(output, declared):
    """Every problem with `output` as the census of the whole corpus."""
    found, problems = records(output)
    seen = set()
    for name, axioms in found:
        if name in seen:
            problems.append(f"{name} has more than one record")
        seen.add(name)
        for axiom in axioms:
            if axiom not in STANDARD:
                problems.append(f"{name} depends on {axiom}")
    if len(found) < declared:
        problems.append(f"{len(found)} records for {declared} declared theorems")
    return problems


def main(argv):
    if len(argv) == 3 and argv[1] == "--census":
        problems = census(sys.stdin.read(), int(argv[2]))
        for p in problems:
            print(f"axiom census: {p}", file=sys.stderr)
        return 1 if problems else 0
    if len(argv) != 2:
        print(__doc__.strip().splitlines()[-2], file=sys.stderr)
        return 2
    with open(argv[1], encoding="utf-8") as f:
        profile_text = f.read()
    problems = check(profile_text, sys.stdin.read())
    for p in problems:
        print(f"axiom profile: {p}", file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
