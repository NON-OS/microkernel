#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""The matrix of the fuzz job, from fuzz/targets.json held to the tree.

Every [[bin]] of every tracked */fuzz/Cargo.toml must be named in
fuzz/targets.json, under "ci" (fuzzed by the workflow) or "not_in_ci", and
every name there must still be a target, so the list cannot drift from the
tree either way. Every target the parser table of fuzz/README.md names is
fuzzed in CI: a reader of untrusted bytes is fuzzed every night, never set
aside in not_in_ci. Prints the matrix as JSON ({"include": [...]}) and, under
Actions, writes it to $GITHUB_OUTPUT as `matrix` and the targets left out to
the job summary.

    nonos-ci/fuzz_targets.py [--check]
"""

import json
import os
import re
import subprocess
import sys
import tomllib

LIST = "fuzz/targets.json"
README = "fuzz/README.md"
PARSERS = "## The parsers of untrusted bytes and their targets"


def tree_targets():
    """(crate, target) for every fuzz binary in a tracked fuzz/Cargo.toml."""
    out = set()
    files = subprocess.run(["git", "ls-files", "*fuzz/Cargo.toml"], check=True,
                           capture_output=True, text=True).stdout.split()
    for path in files:
        crate = os.path.dirname(os.path.dirname(path))
        with open(path, "rb") as src:
            for b in tomllib.load(src).get("bin", []):
                out.add((crate, b["name"]))
    return out


def parser_targets(text, tree):
    """(crate, target) for each fuzz target the parser table names: in the
    target column, each code span that is a target of the crate named by the
    last crate span before it, so one crate may head several targets."""
    out = set()
    table = text.split(PARSERS, 1)[1].split("\n## ", 1)[0] if PARSERS in text else ""
    for line in table.splitlines():
        cells = line.strip().strip("|").split("|")
        if len(cells) < 3:
            continue
        spans = re.findall(r"`([^`]+)`", cells[-1])
        out |= headed(spans, tree)
    return out


def slug(crate, target):
    return f"{crate.replace('/', '-')}-{target}"


def main():
    os.chdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
    with open(LIST, encoding="utf-8") as src:
        listed = json.load(src)
    ci = [(t["crate"], t["target"]) for t in listed["ci"]]
    left = [(t["crate"], t["target"]) for t in listed["not_in_ci"]]
    tree = tree_targets()
    errors = []
    seen = set()
    for pair in ci + left:
        if pair in seen:
            errors.append(f"{pair[0]} {pair[1]}: named twice in {LIST}")
        seen.add(pair)
        if pair not in tree:
            errors.append(f"{pair[0]} {pair[1]}: named in {LIST} but no fuzz/Cargo.toml has it")
    for pair in sorted(tree - seen):
        errors.append(f"{pair[0]} {pair[1]}: a fuzz target {LIST} does not name (add it to ci or not_in_ci)")
    with open(README, encoding="utf-8") as src:
        parsers = parser_targets(src.read(), tree)
    if not parsers:
        errors.append(f"{README}: no parser table, or no target in it")
    for pair in sorted(parsers - set(ci)):
        errors.append(f"{pair[0]} {pair[1]}: a parser {README} names, not fuzzed in CI (move it to ci)")
    if errors:
        for e in errors:
            print(f"::error file={LIST}::{e}", file=sys.stderr)
        return 1
    if "--check" in sys.argv:
        print(f"fuzz_targets: {len(ci)} fuzzed in CI, {len(left)} not, {len(tree)} in the tree")
        return 0

    matrix = {"include": [
        {"crate": t["crate"], "target": t["target"], "seed": bool(t.get("seed")),
         "slug": slug(t["crate"], t["target"]), "minutes": t.get("minutes", 30)}
        for t in listed["ci"]]}
    text = json.dumps(matrix, separators=(",", ":"))
    print(text)
    if os.environ.get("GITHUB_OUTPUT"):
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as out:
            out.write(f"matrix={text}\n")
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as out:
            out.write(f"{len(ci)} fuzz targets run here; {len(left)} are not fuzzed in CI ({LIST}):\n\n")
            out.write("".join(f"- `{c}` `{t}`\n" for c, t in left))
    return 0


def headed(spans, tree):
    """(crate, target) for each of `spans` that is a target of the crate
    named by the last crate span before it."""
    out, crate = set(), None
    crates = {c for c, _ in tree}
    for span in spans:
        if span in crates:
            crate = span
        elif (crate, span) in tree:
            out.add((crate, span))
    return out


if __name__ == "__main__":
    raise SystemExit(main())
