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
aside in not_in_ci.

GitHub takes at most 256 jobs in a matrix, and there are more targets than
that, so the targets are packed into jobs: in crate order, so one job builds
a crate's dependencies once, each job holding as many targets as its run
minutes and build allowance fit in JOB_MINUTES. A job runs its targets one
after another (nonos-ci/fuzz-group.sh). A plan past MATRIX_MAX jobs, or a
target no job can hold, fails here by name rather than in GitHub with no job
started. Prints the matrix as JSON ({"include": [...]}) and, under Actions,
writes it to $GITHUB_OUTPUT as `matrix` and the plan and the targets left
out to the job summary.

    nonos-ci/fuzz_targets.py [--check] [--minutes N]
"""

import hashlib

import json
import os
import re
import subprocess
import sys
import tomllib

LIST = "fuzz/targets.json"
README = "fuzz/README.md"
PARSERS = "## The parsers of untrusted bytes and their targets"
# The most jobs GitHub starts from one matrix.
MATRIX_MAX = 256
# What one job may take, in minutes, under its 300-minute limit: the setup of
# the runner (toolchain, cargo-fuzz, the corpus cache) once, a cold build of
# the first target of each crate, a warm build of each further one, and the
# run minutes of every target.
JOB_MINUTES = 290
# What each target gets a night when it names no shorter run, so that a night
# fits in one day on the few jobs the workflow starts at once.
NIGHTLY_MINUTES = 8
SETUP = 15
FIRST_BUILD = 10
NEXT_BUILD = 2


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
    for t in listed["ci"]:
        if t.get("seed") and not os.path.isfile(f"{t['crate']}/fuzz/seed.py"):
            errors.append(f"{t['crate']} {t['target']}: {LIST} asks for its seeds and the crate has no fuzz/seed.py")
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
    minutes = override(sys.argv)
    targets = [{"crate": t["crate"], "target": t["target"], "seed": bool(t.get("seed")),
                "slug": slug(t["crate"], t["target"]), "minutes": minutes or t.get("minutes", NIGHTLY_MINUTES)}
               for t in listed["ci"]]
    try:
        jobs = plan(targets)
    except ValueError as why:
        print(f"::error file={LIST}::{why}", file=sys.stderr)
        return 1
    if "--check" in sys.argv:
        print(f"fuzz_targets: {len(ci)} fuzzed in CI in {len(jobs)} jobs, {len(left)} not, {len(tree)} in the tree")
        return 0
    matrix = {"include": jobs}
    text = json.dumps(matrix, separators=(",", ":"))
    print(text)
    if os.environ.get("GITHUB_OUTPUT"):
        with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as out:
            out.write(f"matrix={text}\n")
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as out:
            out.write(f"{len(ci)} fuzz targets run here in {len(jobs)} jobs of at most {JOB_MINUTES} minutes; "
                      f"{len(left)} are not fuzzed in CI ({LIST}):\n\n")
            out.write("".join(f"- `{c}` `{t}`\n" for c, t in left))
    return 0


def override(argv):
    """The run minutes --minutes N gives every target, or None."""
    if "--minutes" not in argv:
        return None
    given = argv[argv.index("--minutes") + 1] if argv.index("--minutes") + 1 < len(argv) else ""
    if not given:
        return None
    if not given.isdigit() or int(given) < 1:
        raise SystemExit(f"fuzz_targets: --minutes takes a whole number of minutes, not {given!r}")
    return int(given)


def cost(target, first):
    """The minutes `target` takes in a job: its build, cold when it is the
    first of its crate there, and its run."""
    return (FIRST_BUILD if first else NEXT_BUILD) + target["minutes"]


def plan(targets):
    """The jobs: `targets` in crate order, each job filled while its setup,
    builds and runs fit JOB_MINUTES. ValueError for a target no job holds,
    or for more jobs than a matrix takes."""
    jobs, cur, used, crates = [], [], SETUP, set()
    for t in sorted(targets, key=lambda t: (t["crate"], t["target"])):
        if SETUP + cost(t, True) > JOB_MINUTES:
            raise ValueError(f"{t['crate']} {t['target']}: {t['minutes']} run minutes do not fit a job of "
                             f"{JOB_MINUTES} minutes")
        c = cost(t, t["crate"] not in crates)
        if cur and used + c > JOB_MINUTES:
            jobs.append(cur)
            cur, used, crates = [], SETUP, set()
            c = cost(t, True)
        cur.append(t)
        used += c
        crates.add(t["crate"])
    if cur:
        jobs.append(cur)
    if len(jobs) > MATRIX_MAX:
        raise ValueError(f"{len(targets)} targets need {len(jobs)} jobs of {JOB_MINUTES} minutes, and a matrix "
                         f"starts at most {MATRIX_MAX}: give fewer minutes a target")
    return [job(i, ts) for i, ts in enumerate(jobs, 1)]


def job(i, targets):
    """One matrix entry: its name, the targets in it, their corpus folders
    for the cache, and a key from the targets it holds, so a job of the
    same targets on a later night restores their corpus."""
    slugs = [t["slug"] for t in targets]
    return {"name": f"{i:02d}", "count": len(targets),
            "minutes": SETUP + sum(cost(t, t["crate"] not in {u["crate"] for u in targets[:k]})
                                   for k, t in enumerate(targets)),
            "key": hashlib.sha256("\n".join(slugs).encode()).hexdigest()[:16],
            "corpora": "\n".join(f"{t['crate']}/fuzz/corpus/{t['target']}" for t in targets),
            "targets": json.dumps(targets, separators=(",", ":"))}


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
