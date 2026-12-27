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
"""Every Python test under tools/ runs in a lane.

A lane here is a unittest command one of LANES runs: a discover
(`-m unittest discover -s DIR [-t TOP] [-p PATTERN]`) reaches each file under
DIR, through packages only, whose name PATTERN matches (test*.py when none is
given); a module run (`(cd tools && python3 -m unittest pkg.module)`) reaches
that one file. A tools/**/test_*.py that no lane reaches fails, named: a suite
that runs nowhere rots unseen, as the market catalogue's once did. It reads
the lanes as text; it never runs a test.

In the flake, static-tree runs run-static-checks.sh with NONOS_STATIC_IN_FLAKE
set, which skips each block between FLAKE_BEGIN and FLAKE_END. There every
test file must still be reached by a flake check or by the file outside those
blocks, and a block may hold only the suites and commands OWNERS run on the
same system, so a suite taken out of both fails here, named.
"""

import argparse
import fnmatch
import re
import sys
import tempfile
from pathlib import Path

LANES = ("tools/nix/checks.nix", "nonos-ci/run-static-checks.sh")
DISCOVER = re.compile(r"-m unittest discover\s+-s\s+(\S+)((?:\s+-[tp]\s+\S+)*)")
OPTION = re.compile(r"-([tp])\s+(\S+)")
# One run may name several modules; each is reached.
MODULE = re.compile(r"cd tools && python3 -m unittest(?:\s+-q)?((?:\s+[\w.]+)+)")
# A shell loop over suites: its body once for each word, the variable put in.
LOOP = re.compile(r"for (\w+) in ([^;\n]*); do\n(.*?)\n\s*done\b", re.S)
# The blocks static-tree skips in the flake, and the checks that run them there.
FLAKE_BEGIN = 'if [ -z "${NONOS_STATIC_IN_FLAKE:-}" ]; then'
FLAKE_END = "fi # NONOS_STATIC_IN_FLAKE"
OWNERS = ("static-hygiene", "market-catalogue-mutants")
# A command of a block other than a unittest run: the program and its flags.
PROGRAM = re.compile(r"python3 (?:-I\s+)?((?:scripts|tools)/[\w./-]+(?:[ \t]+--?[\w-]+)*)")


def unrolled(text):
    """`text` with each loop over suites written out, once per word."""
    return LOOP.sub(lambda m: "\n".join(m.group(3).replace("${%s}" % m.group(1), w).replace("$" + m.group(1), w)
                                        for w in m.group(2).split()), text)


def commands(text):
    """(dir, pattern) for each discover and each module run, in tools/ terms."""
    text = unrolled(text.replace("\\\n", " "))
    out = []
    for m in DISCOVER.finditer(text):
        opts = dict(OPTION.findall(m.group(2)))
        out.append((m.group(1).strip("'\""), opts.get("p", "test*.py").strip("'\"")))
    for m in MODULE.finditer(text):
        for name in m.group(1).split():
            *pkg, mod = name.split(".")
            out.append(("tools/" + "/".join(pkg), mod + ".py"))
    return out


def reached(root, start, pattern):
    """The files a discover from `start` with `pattern` runs."""
    base = root / start
    if not base.is_dir():
        return set()
    found, todo = set(), [base]
    while todo:
        d = todo.pop()
        for p in sorted(d.iterdir()):
            if p.is_dir() and (p / "__init__.py").is_file():
                todo.append(p)
            elif p.is_file() and fnmatch.fnmatch(p.name, pattern):
                found.add(p.relative_to(root).as_posix())
    return found


def unreached(root):
    tests_ = tests(root)
    ran = set()
    for lane in LANES:
        at = root / lane
        for start, pattern in commands(at.read_text() if at.is_file() else ""):
            ran |= reached(root, start, pattern)
    return sorted(tests_ - ran)


def files(root, lanes):
    """Every file the commands of `lanes` reach."""
    out = set()
    for start, pattern in commands(lanes):
        out |= reached(root, start, pattern)
    return out


def blocks(text):
    """(the text outside the skipped blocks, the text of each block, problems)."""
    outside, inside, problems, cur = [], [], [], None
    for n, line in enumerate(text.splitlines(), 1):
        if line.strip() == FLAKE_BEGIN:
            if cur is not None:
                problems.append(f"line {n}: a skipped block opens inside another")
            cur = []
        elif line.strip() == FLAKE_END:
            if cur is None:
                problems.append(f"line {n}: a skipped block closes that never opened")
            else:
                inside.append("\n".join(cur))
            cur = None
        else:
            (outside if cur is None else cur).append(line)
    if cur is not None:
        problems.append("a skipped block never closes")
    return "\n".join(outside), inside, problems


def owned(nix):
    """The text of the checks in OWNERS, each from its name to its list's end."""
    out = []
    for name in OWNERS:
        at = nix.find(f"{name} = static")
        out.append(nix[at:nix.find("]);", at)] if at >= 0 else "")
    return "\n".join(out)


def tests(root):
    return {p.relative_to(root).as_posix() for p in (root / "tools").rglob("test_*.py")
            if "__pycache__" not in p.parts}


def flake_problems(root, nix=None, sh=None):
    """What breaks the flake view: a test file no flake check reaches once
    static-tree skips its blocks, and a block holding what OWNERS do not run."""
    nix = (root / LANES[0]).read_text() if nix is None else nix
    sh = (root / LANES[1]).read_text() if sh is None and (root / LANES[1]).is_file() else (sh or "")
    outside, inside, out = blocks(sh)
    for f in sorted(tests(root) - files(root, nix) - files(root, outside)):
        out.append(f"{f} runs in no check of the flake")
    owner = owned(nix)
    have = files(root, owner)
    for block in inside:
        for f in sorted(files(root, block) - have):
            out.append(f"{f} is skipped in the flake, but {' and '.join(OWNERS)} do not run it")
        for cmd in PROGRAM.findall(block.replace("\\\n", " ")):
            if f'"{cmd.strip()}"' not in owner:
                out.append(f"{cmd.strip()} is skipped in the flake, but {' and '.join(OWNERS)} do not run it")
    return out


def fixture(lanes, sh=""):
    """A tree of four suites under tools/, `lanes` as the nix lane and `sh`
    as the static lane."""
    root = Path(tempfile.mkdtemp())
    for f in ("a/test_x.py", "b/test_y.py", "b/test_mutants.py", "c/deep/test_z.py", "d/test_w.py"):
        (root / "tools" / f).parent.mkdir(parents=True, exist_ok=True)
        (root / "tools" / f).write_text("")
    for pkg in ("a", "b", "c", "c/deep", "d"):
        (root / "tools" / pkg / "__init__.py").write_text("")
    (root / LANES[0]).parent.mkdir(parents=True)
    (root / LANES[0]).write_text(lanes)
    if sh:
        (root / LANES[1]).parent.mkdir(parents=True, exist_ok=True)
        (root / LANES[1]).write_text(sh)
    return root


def self_test(find=unreached, say=True):
    """Each rule bites: an unlisted suite fails, a pattern that leaves a file
    out fails it, a package below a discover is reached, a module run reaches
    its one file. `find` is the rule under test, so a mutant is proved caught."""
    every = ("-m unittest discover -s tools/a -p 'test_*.py'\n"
             "-m unittest discover -s tools/b -t tools \\\n  -p 'test_[!m]*.py'\n"
             "-m unittest discover -s tools/b -t tools -p 'test_mutants.py'\n"
             "-m unittest discover -s tools/c\n(cd tools && python3 -m unittest -q d.test_w)\n")
    cases = [
        (every, []),
        (every.replace("-p 'test_mutants.py'", "-p 'test_none.py'"), ["tools/b/test_mutants.py"]),
        (every.replace("-s tools/c", "-s tools/nowhere"), ["tools/c/deep/test_z.py"]),
        (every.replace("d.test_w", "d.test_v"), ["tools/d/test_w.py"]),
    ]
    bad = [lanes for lanes, want in cases if find(fixture(lanes)) != want]
    for lanes in bad if say else ():
        print(f"tool-suites: self-test failed on lanes:\n{lanes}")
    return 1 if bad else 0


def flake_self_test(find=flake_problems, say=True, real=Path(".")):
    """Each flake rule bites: a suite a block skips that no flake check runs,
    a block holding a suite or a command only another check runs, a block
    left open; and on the tree itself, the first suite of a block taken out
    of OWNERS as well is named."""
    hyg = ('static-hygiene = static "hygiene" (scripts [\n'
           '  "-m unittest discover -s tools/a -p \'test_*.py\'"\n'
           '  "scripts/check_x.py --self-test"\n]);\n'
           'static-abi = static "abi" (scripts [\n  "-m unittest discover -s tools/d -p \'test_*.py\'"\n]);\n'
           "-m unittest discover -s tools/b\n-m unittest discover -s tools/c\n")
    sh = (FLAKE_BEGIN + "\n  for s in a; do\n    python3 -m unittest discover -s \"tools/${s}\" -p 'test_*.py'\n  done\n"
          "  python3 scripts/check_x.py --self-test 2>&1\n" + FLAKE_END + "\n")
    cases = [
        (hyg, sh, []),
        (hyg.replace("-s tools/a ", "-s tools/none "), sh,
         ["tools/a/test_x.py runs in no check of the flake",
          f"tools/a/test_x.py is skipped in the flake, but {' and '.join(OWNERS)} do not run it"]),
        (hyg, sh.replace("in a;", "in d;"),
         [f"tools/d/test_w.py is skipped in the flake, but {' and '.join(OWNERS)} do not run it"]),
        (hyg, sh.replace("check_x.py --self-test 2", "check_x.py --strict 2"),
         [f"scripts/check_x.py --strict is skipped in the flake, but {' and '.join(OWNERS)} do not run it"]),
        (hyg, sh.replace(FLAKE_END + "\n", ""), ["a skipped block never closes"]),
    ]
    bad = [(nix, s) for nix, s, want in cases if find(fixture(nix, s)) != want]
    if (real / LANES[1]).is_file():
        nix, text = (real / LANES[0]).read_text(), (real / LANES[1]).read_text()
        first = next((d for b in blocks(text)[1] for d, _ in commands(b) if files(real, f"-m unittest discover -s {d}")), None)
        gone = DISCOVER.sub(lambda m: "" if m.group(1).strip("'\"") == first else m.group(0), nix)
        named = [p for p in find(real, gone, text) if p.endswith("runs in no check of the flake")]
        if first is None or not named or not all(p.startswith(first + "/") for p in named):
            bad.append(("the tree, less " + str(first), ""))
    for nix, s in bad if say else ():
        print(f"tool-suites: flake self-test failed on lanes:\n{nix}\n{s}")
    return 1 if bad else 0


def mutant_caught():
    """The rule with every file taken as reached: the self-test must fail it.
    So must the flake rule with no block skipped, and with no owner held."""
    blind = lambda root, nix=None, sh=None: flake_problems(root, nix, (sh if sh is not None else (
        (root / LANES[1]).read_text() if (root / LANES[1]).is_file() else "")).replace(FLAKE_BEGIN, "").replace(FLAKE_END, ""))
    return (self_test(lambda root: [], say=False) != 0 and flake_self_test(blind, say=False) != 0
            and flake_self_test(lambda root, nix=None, sh=None: [], say=False) != 0)


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", type=Path, default=Path("."))
    ap.add_argument("--self-test", action="store_true", help="prove each rule bites, and its mutant is caught")
    args = ap.parse_args()
    if args.self_test:
        failed = self_test() or flake_self_test(real=args.root)
        if not mutant_caught():
            print("tool-suites: a rule that reaches every file passed the self-test")
            failed = 1
        print(f"tool-suites: self-test {'failed' if failed else 'passed'}")
        return failed
    left = unreached(args.root)
    for f in left:
        print(f"tool-suites: {f} runs in no lane ({', '.join(LANES)})")
    print(f"tool-suites: {len(left)} suite file(s) in no lane")
    flake = flake_problems(args.root)
    for p in flake:
        print(f"tool-suites: {p}")
    print(f"tool-suites: {len(flake)} problem(s) in the flake, where static-tree skips what {' and '.join(OWNERS)} run")
    return 1 if left or flake else 0


if __name__ == "__main__":
    sys.exit(main())
