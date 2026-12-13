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
"""The case list of r-test, userland/nonos_r/suite/cases.txt, held to the
sets of the pinned release (sets.py):
  run FILE RULE ENV    a file of tests/, run by an R of its own; RULE is
                       diff, note or status (sets.py), ENV c or r2
  skip FILE REASON     a file r-test leaves out, with the reason
Every file of the sets is listed once, as a run line with the rule and
environment of make or as a skip line; every file of sets.LEFT_OUT is a
skip line with its reason; the five files that start a program are skip
lines with theirs. An unknown line, a file listed twice or left out, or a
run line with no file in the tree refuses the list.

    python3 -m nonos_r.select TREE CASES    check CASES against TREE"""

import os
import sys

from . import sets

# The files of the sets that start a program through system() or pipe().
STARTS = {
    "reg-tests-1a.R": "starts cat by system: NONOS refuses the start (status 127), Linux runs it",
    "reg-tests-1c.R": "starts programs by system and pipe: NONOS refuses each start (status 127), Linux runs them",
    "reg-tests-1e.R": "starts chown by system: NONOS refuses the start (status 127), Linux runs it",
    "reg-examples1.R": "starts lsof and the pager by system: NONOS refuses each start (status 127), Linux runs them",
    "reg-packages.R": "starts R CMD build and cp by system: NONOS refuses each start (status 127), Linux runs them",
}
RULES = ("diff", "note", "status")
WHY_MAX = 119


def parse(text):
    """[(kind, file, fields)] of the lines; a malformed line is refused."""
    out = []
    for n, line in enumerate(text.splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        kind, _, rest = line.partition(" ")
        if kind == "run" and len(rest.split()) == 3 and rest.split()[1] in RULES \
                and rest.split()[2] in ("c", "r2"):
            out.append(("run", rest.split()[0], tuple(rest.split()[1:])))
        elif kind == "skip" and len(rest.split(" ", 1)) == 2 and len(rest.split(" ", 1)[1]) <= WHY_MAX:
            f, why = rest.split(" ", 1)
            out.append(("skip", f, why))
        else:
            raise SystemExit(f"nonos_r: line {n} is not a run or skip line: {line}")
    return out


def present(tree, name):
    """The file is in tests/ of the tree, or made there from its .Rin."""
    base = os.path.join(tree, "tests", name)
    return os.path.isfile(base) or os.path.isfile(base[:-2] + ".Rin")


def check(tree, text):
    """The run lines [(file, rule, env)] of a list that holds to the tree."""
    want = {f: (rule, "r2" if r2 else "c") for f, rule, r2 in sets.read(tree)}
    seen, runs = set(), []
    for kind, f, fields in parse(text):
        if f in seen:
            raise SystemExit(f"nonos_r: {f} is listed twice")
        seen.add(f)
        if f not in want and f not in sets.LEFT_OUT:
            raise SystemExit(f"nonos_r: {f} is in no set of the release")
        if kind == "skip":
            must = sets.LEFT_OUT.get(f, STARTS.get(f))
            if must is not None and fields != must:
                raise SystemExit(f"nonos_r: the skip of {f} must give: {must}")
            continue
        if f in sets.LEFT_OUT or f in STARTS:
            raise SystemExit(f"nonos_r: {f} is a skip line, not a run line")
        if fields != want[f]:
            raise SystemExit(f"nonos_r: {f} runs as {' '.join(want[f])} under make")
        if not present(tree, f):
            raise SystemExit(f"nonos_r: no tests/{f} in the tree")
        runs.append((f,) + fields)
    missing = sorted((set(want) | set(sets.LEFT_OUT)) - seen)
    if missing:
        raise SystemExit(f"nonos_r: the list leaves out {', '.join(missing)}")
    return runs


def main(argv=None):
    a = sys.argv[1:] if argv is None else argv
    if len(a) != 2:
        print("usage: python3 -m nonos_r.select TREE CASES", file=sys.stderr)
        return 2
    with open(a[1], encoding="utf-8") as f:
        runs = check(a[0], f.read())
    print(f"nonos_r.select: {len(runs)} run lines hold to the sets of the release")
    return 0


if __name__ == "__main__":
    sys.exit(main())
