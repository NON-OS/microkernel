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
"""Every test file of the tools of the repository runs in a lane.

A test file is a test_*.py, *_test.py, test_*.sh or *_test.sh under ROOTS
(benchmarks, tools, scripts, nonos-ci, verification); the tests a benchmark
task seals to grade the answer of an agent (tests/sealed, tests/visible) fail
on the task as it starts, by design, so they are not its suites.
A lane is a command one of LANES runs: a discover
(`-m unittest discover -s DIR [-t TOP] [-p PATTERN]`) reaches each file under
DIR, through packages only, whose name PATTERN matches (test*.py when none is
given); a module run (`(cd DIR && python3 -m unittest pkg.module)`) reaches
that one file, as does a file a unittest, python3 or bash run names; a
`cd DIR &&` before the command, or the working-directory of a workflow step,
is where its names are read from. A test file that no lane reaches fails, named,
unless NAMED lists it with why: a suite that runs nowhere rots unseen, as the
suites of the market catalogue and the benchmarks did. A line of NAMED fails once its
file is reached or gone, so the list only shrinks. It reads the lanes as text;
it never runs a test.

--changed BASE runs the suites a change since BASE can break, so the landing
checks (nonos-ci/local-checks.sh) see one before main does: each suite whose
folder names a changed walk of booted rows (*.steps) or globs for walks, and
each suite of tools/ or nonos-ci/ with a changed input. Its inputs are its
folder, every path of the tree a string of its Python names (a file, a folder
below the top, a pattern where {name} and * stand for a part), each package of
tools/ it imports and, in a folder that is no package, the module beside it
that it imports. It runs too, as the static run starts it, each check script
(check*.sh) the static run starts with fixed arguments whose inputs changed:
the paths among its arguments, the script, the paths it names, the scripts
and launchers it runs in turn and the packages of tools/ they run.

In the flake, static-tree runs run-static-checks.sh with NONOS_STATIC_IN_FLAKE
set, which skips each block between FLAKE_BEGIN and FLAKE_END. There every
test file must still be reached by a flake check or by the file outside those
blocks, and a block may hold only the suites and commands OWNERS run on the
same system, so a suite taken out of both fails here, named.
"""

import argparse
import fnmatch
from concurrent.futures import ThreadPoolExecutor
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

LANES = ("tools/nix/checks.nix", "nonos-ci/run-static-checks.sh")
# Where else a check starts suites: the landing gate and the workflows.
MORE_LANES = ("nonos-ci/local-checks.sh", ".github/workflows")
ROOTS = ("benchmarks", "tools", "scripts", "nonos-ci", "verification")
TEST_NAME = re.compile(r"^(test_[^/]*|[^/]*_test)\.(py|sh)$")
# The tests a benchmark task holds for the answer an agent writes, not suites of the tree.
GRADERS = re.compile(r"^benchmarks/.+/tests/(sealed|visible)/")
SKIP_DIRS = {"__pycache__", "target", ".git", "node_modules", ".venv"}
NAMED = "scripts/baselines/unstarted-tests.txt"
PY = r"(?:(?:cd\s+([\w./-]+)\s*&&\s*)?python3?\s+(?:-[IBq]\s+)*)?"
DISCOVER = re.compile(PY + r"-m unittest(?:\s+-[qv])?\s+discover\s+-s\s+(\S+)((?:\s+-[tp]\s+\S+)*)")
OPTION = re.compile(r"-([tp])\s+(\S+)")
# One run may name several modules or files; each is reached.
MODULE = re.compile(PY + r"-m unittest((?:\s+-[qv])?(?:\s+(?!discover\b)[\w./-]+)+)")
# A test file a run names and starts as a program.
PROGRAM_RUN = re.compile(r"(?:cd\s+([\w./-]+)\s*&&\s*)?(?:python3?|bash|sh)\s+(?:-[IBeux]+\s+)*([\w./-]+\.(?:py|sh))\b")
# The working-directory of a workflow step, which the names of its run are read from.
STEP = re.compile(r"\n\s*- (?=name:|uses:|run:|id:|if:)")
WORKDIR = re.compile(r"^\s*working-directory:\s*(\S+)\s*$", re.M)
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


def joined(cwd, path):
    """`path` as the root names it, from the folder `cwd` a run starts in."""
    parts = []
    for p in (cwd.strip("'\"").rstrip("/") + "/" + path.strip("'\"")).split("/") if cwd else path.strip("'\"").split("/"):
        if p in ("", "."):
            continue
        if p == ".." and parts:
            parts.pop()
        else:
            parts.append(p)
    return "/".join(parts)


def workdirs(text):
    """The text of a workflow with the working-directory of each step put before its
    unittest and program runs, as a cd."""
    out = []
    for step in STEP.split(text):
        at = WORKDIR.search(step)
        if at and not re.search(r"\bcd\s", step):
            step = re.sub(r"\bpython3 ", f"cd {at.group(1)} && python3 ", step)
        out.append(step)
    return "\n- ".join(out)


def commands(text):
    """(dir, pattern) for each discover, module and file run, named from the root."""
    text = unrolled(text.replace("\\\n", " "))
    out = []
    for m in DISCOVER.finditer(text):
        opts = dict(OPTION.findall(m.group(3)))
        out.append((joined(m.group(1), m.group(2)), opts.get("p", "test*.py").strip("'\"")))
    for m in MODULE.finditer(text):
        cwd = m.group(1) or ""
        for name in m.group(2).split():
            if name.startswith("-"):
                continue
            if name.endswith(".py") or "/" in name:
                path = joined(m.group(1), name)
            else:
                *pkg, mod = name.split(".")
                path = joined(cwd, "/".join(pkg + [mod]) + ".py")
            out.append(tuple(path.rsplit("/", 1)) if "/" in path else ("", path))
    for m in PROGRAM_RUN.finditer(text):
        path = joined(m.group(1), m.group(2))
        if TEST_NAME.match(path.rsplit("/", 1)[-1]):
            out.append(tuple(path.rsplit("/", 1)) if "/" in path else ("", path))
    return out


def reached(root, start, pattern):
    """The files a discover from `start` with `pattern` runs, or the one file
    a run names."""
    base = root / start
    if not any(c in pattern for c in "*?[") and (base / pattern).is_file():
        return {(base / pattern).relative_to(root).as_posix()}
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


def lane_text(root):
    """The text of every lane: LANES, the gate and each workflow, its steps'
    working-directories put in."""
    out = []
    for lane in LANES + MORE_LANES:
        at = root / lane
        for f in sorted(at.glob("*.yml")) if at.is_dir() else [at] if at.is_file() else []:
            text = f.read_text()
            out.append(workdirs(text) if f.suffix == ".yml" else text)
    return "\n".join(out)


def named(root):
    """{path: why} of NAMED, and the lines that do not parse."""
    at, out, bad = root / NAMED, {}, []
    for n, line in enumerate(at.read_text().splitlines() if at.is_file() else [], 1):
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        path, _, why = line.partition(" ")
        if not why.strip():
            bad.append(f"{NAMED}:{n}: {path} names no reason")
        out[path] = why.strip()
    return out, bad


def unreached(root):
    """Each test file no lane reaches and NAMED does not hold, and each line
    of NAMED that no longer needs to be there."""
    ran = files(root, lane_text(root))
    left = all_tests(root) - ran
    held, out = named(root)
    out += [f"{f} runs in no lane" for f in sorted(left - set(held))]
    out += [f"{NAMED}: {f} is reached now, so its line goes" for f in sorted(set(held) & ran)]
    out += [f"{NAMED}: {f} is no test file of the tree" for f in sorted(set(held) - all_tests(root) - ran)]
    return out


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
    """The Python tests under tools/, which the flake view holds."""
    return {p.relative_to(root).as_posix() for p in (root / "tools").rglob("test_*.py")
            if "__pycache__" not in p.parts}


def all_tests(root):
    """Every test file under ROOTS, the graders of benchmark tasks left out."""
    out = set()
    for top in ROOTS:
        for d, dirs, names in os.walk(root / top):
            dirs[:] = [x for x in dirs if x not in SKIP_DIRS]
            for n in names:
                rel = (Path(d) / n).relative_to(root).as_posix()
                if TEST_NAME.match(n) and not GRADERS.match(rel):
                    out.add(rel)
    return out


# A Python file that reads walks: a walk named in a string, or a glob of them.
WALK_NAME = re.compile(r"""["'][^"'\n]*?([\w.{}-]+\.steps)["']""")
WALK_GLOB = re.compile(r"""\*\.steps\b""")


def walk_readers(root):
    """{folder: (walk names, globs walks)} of each folder holding test files
    whose Python names a walk or globs for walks."""
    out = {}
    for f in sorted(all_tests(root)):
        d = f.rsplit("/", 1)[0]
        if d in out or not f.endswith(".py"):
            continue
        names, glob = set(), False
        for py in (root / d).glob("*.py"):
            text = py.read_text(errors="replace")
            names |= set(WALK_NAME.findall(text))
            glob = glob or bool(WALK_GLOB.search(text))
        if names or glob:
            out[d] = (names, glob)
    return out


def reads(entry, walk):
    """Whether the (names, glob) of a folder reads `walk`: by its name, or by a
    name made of a pattern ({scene}.steps), or by a glob."""
    names, glob = entry
    base = walk.rsplit("/", 1)[-1]
    return glob or base in names or any("{" in n for n in names)


def changed(root, base, *spec):
    out = subprocess.run(["git", "diff", "--no-renames", "--name-only", f"{base}...HEAD", "--", *spec], cwd=root,
                         capture_output=True, text=True, check=True).stdout.split()
    return sorted(out)


def walk_suites(root, walks):
    """The folders whose suites read any of `walks`."""
    readers = walk_readers(root)
    return sorted(d for d, e in readers.items() if any(reads(e, w) for w in walks))


# What a suite of tools/ or nonos-ci/ reads, besides its folder: a path of the
# tree a string of its Python names (a file, or a folder below the top), a
# pattern of them ({name} and * stand for any part), and a package of tools/
# it imports; in a folder that is no package, a module beside it that it imports.
LITERAL = re.compile(r"""["']([\w.{}*/-]+)["']""")
IMPORT = re.compile(r"^\s*(?:from|import)\s+(?:tools\.)?(\w+)", re.M)
INPUT_ROOTS = ("tools", "nonos-ci")


def inputs(root, folder, pys):
    """(prefixes, patterns) of what the Python files `pys` of `folder` read."""
    prefixes, patterns = {folder + "/"}, set()
    seen, todo = set(), list(pys)
    while todo:
        py = todo.pop()
        if py in seen:
            continue
        seen.add(py)
        text = (root / py).read_text(errors="replace")
        for lit in LITERAL.findall(text):
            lit = lit.strip("/")
            if "{" in lit or "*" in lit:
                pat = re.sub(r"\{[^}]*\}", "*", lit)
                head = pat.split("/", 1)[0]
                if "/" in pat and "*" not in head and (root / head).is_dir():
                    patterns.add(pat)
            elif lit not in ("", ".", "..") and ".." not in lit.split("/"):
                if (root / lit).is_file():
                    prefixes.add(lit)
                elif "/" in lit and (root / lit).is_dir():
                    prefixes.add(lit + "/")
                elif "/" in lit and not (root / lit).exists():
                    prefixes |= {lit, lit + "/"}  # gone: a suite that reads it fails
        for name in IMPORT.findall(text):
            if (root / "tools" / name / "__init__.py").is_file():
                prefixes.add(f"tools/{name}/")
            elif (root / folder / f"{name}.py").is_file():
                todo.append(f"{folder}/{name}.py")
    return prefixes, patterns


def touches(entry, files):
    prefixes, patterns = entry
    return any(any(f == p or (p.endswith("/") and f.startswith(p)) for p in prefixes)
               or any(fnmatch.fnmatch(f, x) for x in patterns) for f in files)


def units(root):
    """{(folder, file name or None): inputs} of the suites of INPUT_ROOTS: a
    package folder as a whole, a test file of a plain folder, or of shell, alone."""
    out, names = {}, named(root)[0]
    for f in sorted(all_tests(root)):
        if f.split("/", 1)[0] not in INPUT_ROOTS:
            continue
        d, name = f.rsplit("/", 1)
        if name[:-3].endswith("mutants") or f in names:
            continue
        if name.endswith(".py") and (root / d / "__init__.py").is_file():
            if (d, None) not in out:
                pys = [p.relative_to(root).as_posix() for p in sorted((root / d).glob("*.py"))
                       if not p.stem.endswith("mutants")]
                out[(d, None)] = inputs(root, d, pys)
        else:
            out[(d, name)] = inputs(root, d, [f])
    return out


def changed_suites(root, files):
    """The runs whose suites read a walk among `files`, or any of `files` as
    an input: (folder, None) stands for the suites of the folder, (folder, name) for one file."""
    walks = [f for f in files if f.endswith(".steps")]
    picked = {(d, None) for d in walk_suites(root, walks)}
    for unit, entry in units(root).items():
        if unit not in picked and (unit[0], None) not in picked and touches(entry, files):
            picked.add(unit)
    return sorted(picked, key=lambda u: (u[0], u[1] or ""))


# A check script the static run starts with fixed arguments (`bash x/check-y.sh A B`).
STATIC_CHECK = re.compile(r"\bbash\s+([\w./-]*/check[\w.-]*\.sh)([^\n)|;&>]*)")
# What a shell script names: a path after a variable ($HERE/x, "$ROOT/x"), a
# path of the tree from the root, and a package of tools/ run with python3 -m.
# A script or launcher it runs (bash, sh, exec, source or .) is read in turn.
SH_RUNS = re.compile(r"""(?:\bbash|\bsh|\bexec|\bsource|^\s*\.|;\s*\.)\s+"?((?:\$\{?\w+\}?/)?[\w./-]+)""", re.M)
SH_AFTER_VAR = re.compile(r"""\$\{?\w+\}?"?/((?:\.\./)*[\w.-]+(?:/[\w.-]+)*)""")
SH_PATH = re.compile(r"""(?<![\w$./-])((?:[\w.-]+/)+[\w.-]+)""")
SH_MODULE = re.compile(r"-m\s+(?:tools\.)?(\w+)")


def static_checks(root):
    """{script: argv} of each check script run-static-checks.sh starts, with
    fixed arguments only: one an argument of which is a variable is left to
    the step that runs it (check-docs.sh is the documentation step)."""
    at = root / LANES[1]
    text = unrolled(at.read_text().replace("\\\n", " ")) if at.is_file() else ""
    out = {}
    for m in STATIC_CHECK.finditer(text):
        args = re.sub(r"\s\d?$", "", m.group(2).rstrip()).split()
        if (root / m.group(1)).is_file() and "$" not in m.group(2):
            out.setdefault(m.group(1), [a.strip("'\"") for a in args])
    return out


def script_inputs(root, script, args=()):
    """(prefixes, ()) of what `script` run with `args` reads: the paths among
    its arguments, itself, each path it names by a
    variable (against its folder and each folder above it) or from the root,
    the scripts and launchers among them in turn, and the packages of tools/
    they run with python3 -m."""
    root = Path(root).resolve()
    prefixes = {a.strip("/") + ("/" if (root / a).is_dir() else "") for a in args if (root / a).exists()}
    todo, seen = [(root / script).resolve()], set()
    while todo:
        f = todo.pop()
        if f in seen or not f.is_file() or not f.is_relative_to(root):
            continue
        seen.add(f)
        prefixes.add(f.relative_to(root).as_posix())
        text = f.read_text(errors="replace")
        named = [(root / p) for p in SH_PATH.findall(text)]
        for rel in SH_AFTER_VAR.findall(text):
            named += [d / rel for d in [f.parent, *f.parent.parents] if d.is_relative_to(root)]
        for p in (q.resolve() for q in named):
            if p == root or not p.is_relative_to(root):
                continue
            rel = p.relative_to(root).as_posix()
            prefixes |= {rel + "/"} if p.is_dir() else {rel} if p.exists() else {rel, rel + "/"}
        for run in SH_RUNS.findall(text):
            rel = re.sub(r"^\$\{?\w+\}?/", "", run)
            here = [f.parent, *f.parent.parents] if run.startswith("$") else [root]
            todo += [(d / rel).resolve() for d in here if d.is_relative_to(root) and (d / rel).is_file()]
        for name in SH_MODULE.findall(text):
            if (root / "tools" / name / "__init__.py").is_file():
                prefixes.add(f"tools/{name}/")
    return prefixes, set()


def lane_runs(root):
    """{test file: (how, cwd, top, name)}: how the first lane that reaches the
    file starts it. A discover is "top", its module named from TOP (-t, else
    -s) as discover imports it; a module run is "module", its name as given;
    a program run is "program", the file run as the lane runs it."""
    text = unrolled(lane_text(root).replace("\\\n", " "))
    out = {}
    for m in DISCOVER.finditer(text):
        cwd, start_at = m.group(1) or "", m.group(2).strip("'\"")
        opts = dict(OPTION.findall(m.group(3)))
        top = joined(cwd, opts.get("t", start_at).strip("'\""))
        for f in reached(root, joined(cwd, start_at), opts.get("p", "test*.py").strip("'\"")):
            rel = Path(f).relative_to(top) if top else Path(f)
            out.setdefault(f, ("top", cwd, top, ".".join(rel.with_suffix("").parts)))
    for m in MODULE.finditer(text):
        cwd = m.group(1) or ""
        for name in m.group(2).split():
            if name.startswith("-"):
                continue
            path = joined(cwd, name) if name.endswith(".py") or "/" in name else joined(cwd, name.replace(".", "/") + ".py")
            out.setdefault(path, ("module", cwd, "", name))
    for m in PROGRAM_RUN.finditer(text):
        path = joined(m.group(1), m.group(2))
        if TEST_NAME.match(path.rsplit("/", 1)[-1]):
            out.setdefault(path, ("program", m.group(1) or "", "", m.group(2)))
    return out


def picked_files(root, picked):
    """The test files of the picked suites, their mutants and NAMED left out."""
    left, out = named(root)[0], []
    for d, name in picked:
        if name:
            out.append(f"{d}/{name}")
            continue
        out += [p.relative_to(root).as_posix() for p in sorted((root / d).glob("test_*.py"))
                if not p.stem.endswith("mutants") and p.relative_to(root).as_posix() not in left]
    return out


def run_changed(root, files, base):
    """Run, as their lanes start them, the suites that read a walk or an
    input among `files`; 1 when any fails alone too."""
    how = lane_runs(root)
    groups = {}
    for f in picked_files(root, changed_suites(root, files)):
        if f in how:
            kind, cwd, top, name = how[f]
            # One process for each file, so a failure names its file and the
            # files of a slow folder run side by side.
            key = (kind, cwd, top if kind == "top" else name if kind == "program" else "", f)
            groups.setdefault(key, []).append(name)
    for script, args in static_checks(root).items():
        if touches(script_inputs(root, script, args), files):
            groups[("check", "", " ".join([script, *args]), script)] = []
    print(f"tool-suites: {len(files)} file(s) changed since {base}; "
          f"{sum(map(len, groups.values()))} suite file(s) and "
          f"{sum(k[0] == 'check' for k in groups)} check script(s) of the static run read a walk or an input among them")
    def run(key):
        kind, cwd, extra, _ = key
        names = groups[key]
        if kind == "top":
            argv = [sys.executable, "-c", "import sys, unittest; sys.path.insert(0, sys.argv.pop(1)); "
                    "unittest.main(module=None, argv=['unittest', *sys.argv[1:]])", str((root / extra).resolve()), *names]
        elif kind == "module":
            argv = [sys.executable, "-m", "unittest", *names]
        elif kind == "check":
            argv = ["bash", *extra.split()]
        else:
            argv = ["bash" if extra.endswith(".sh") else sys.executable, extra]
        return key, subprocess.run(argv, cwd=root / cwd, capture_output=True, text=True, check=False)
    def said(key):
        return key[2] if key[0] in ("program", "check") else key[3]
    again = []
    with ThreadPoolExecutor(max_workers=os.cpu_count() or 2) as pool:
        for key, r in pool.map(run, sorted(groups)):
            # A file its lane starts that holds no test case (unittest ends 5
            # on it alone) is no failure: in its lane it runs beside others.
            if r.returncode == 5 and "NO TESTS RAN" in r.stderr:
                print(f"tool-suites: {said(key)}: holds no test case", flush=True)
            elif r.returncode == 0:
                print(f"tool-suites: {said(key)}: passes", flush=True)
            else:
                again.append(key)
    # A suite with a timing bound can miss it while the others load the
    # machine: one that fails side by side runs again alone, and fails
    # only if it fails there too.
    failed = []
    for key in again:
        _, r = run(key)
        print(f"tool-suites: {said(key)}: {'passes alone' if r.returncode == 0 else 'fails'}", flush=True)
        if r.returncode:
            text = r.stdout + r.stderr
            print("\n".join(re.findall(r"^(?:FAIL|ERROR): .*$", text, re.M)[:12] or text.splitlines()[-12:]))
            failed.append(key)
    return 1 if failed else 0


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


def walk_self_test():
    """A walk changed selects the folder that names it and the one that globs
    for walks, and not the folder that reads none."""
    root = Path(tempfile.mkdtemp())
    for f, text in (("tools/a/test_a.py", "open('row.steps')"), ("tools/b/test_b.py", "glob('*.steps')"),
                    ("tools/c/test_c.py", "pass"), ("benchmarks/d/test_d.py", "STEPS = 'other.steps'"),
                    ("tools/e/test_e.py", "f'{name}.steps'")):
        (root / f).parent.mkdir(parents=True, exist_ok=True)
        (root / f).write_text(text)
    got = walk_suites(root, ["userland/x/row.steps"])
    return got == ["tools/a", "tools/b", "tools/e"] and walk_suites(root, []) == [] and input_self_test()


def input_self_test():
    """A changed file selects the suite that names it, globs for it, imports
    the package holding it or holds it, also when it is gone, and not a suite
    that reads none."""
    root = Path(tempfile.mkdtemp())
    for f, text in (("Cargo.toml", ""), ("tools/pk/__init__.py", ""), ("tools/pk/core.py", ""),
                    ("userland/app/x.rs", ""), ("tools/a/__init__.py", ""),
                    ("tools/a/test_a.py", "ROOT / 'Cargo.toml'"), ("tools/b/__init__.py", ""),
                    ("tools/b/test_b.py", "f'userland/{d}/x.rs'"), ("tools/c/__init__.py", ""),
                    ("tools/c/test_c.py", "from tools.pk import core"), ("nonos-ci/plain.py", "'userland/app'"),
                    ("nonos-ci/test_plain.py", "import plain"), ("nonos-ci/test_other.py", "pass"),
                    ("tools/d/__init__.py", ""), ("tools/d/test_d.py", "pass"),
                    ("tools/e/__init__.py", ""), ("tools/e/test_e.py", "ROOT / 'tools/gone/old.py'")):
        (root / f).parent.mkdir(parents=True, exist_ok=True)
        (root / f).write_text(text)
    cases = [(["Cargo.toml"], [("tools/a", None)]), (["userland/app/x.rs"], [("nonos-ci", "test_plain.py"), ("tools/b", None)]),
             (["tools/pk/core.py"], [("tools/c", None)]), (["tools/d/test_d.py"], [("tools/d", None)]),
             (["docs/x.md"], []), (["tools/gone/old.py"], [("tools/e", None)])]
    return all(changed_suites(root, files) == want for files, want in cases)


def static_check_self_test():
    """A check script the static run starts runs when it, a script it runs, a
    package that one runs or a path among its arguments changes; one started
    with a variable argument is left out."""
    root = Path(tempfile.mkdtemp())
    for f, text in (("nonos-ci/run-static-checks.sh",
                     'if out="$(bash u/t/test/check-x.sh 2>&1)"; then :; fi\n'
                     "bash nonos-ci/check-y.sh src/a\nbash nonos-ci/check-z.sh \"${base}\"\n"),
                    ("u/t/test/check-x.sh", 'HERE="$(cd "$(dirname "$0")/.." && pwd)"\nbash "$HERE/run.sh" x\n. "$HERE/gone.sh"\n'),
                    ("u/t/run.sh", "exec python3 -m tools.pk \"$@\"\n"), ("u/t/other.sh", ""),
                    ("tools/pk/__init__.py", ""), ("tools/pk/a.py", ""), ("nonos-ci/check-y.sh", "ls \"$1\"\n"),
                    ("nonos-ci/check-z.sh", ""), ("src/a/x.rs", ""), ("src/b.rs", "")):
        (root / f).parent.mkdir(parents=True, exist_ok=True)
        (root / f).write_text(text)
    checks = static_checks(root)
    picked = lambda f: sorted(c for c, a in checks.items() if touches(script_inputs(root, c, a), [f]))
    return (sorted(checks) == ["nonos-ci/check-y.sh", "u/t/test/check-x.sh"] and checks["nonos-ci/check-y.sh"] == ["src/a"]
            and picked("tools/pk/a.py") == ["u/t/test/check-x.sh"] and picked("u/t/run.sh") == ["u/t/test/check-x.sh"]
            and picked("u/t/gone.sh") == ["u/t/test/check-x.sh"]
            and picked("src/a/x.rs") == ["nonos-ci/check-y.sh"] and picked("u/t/other.sh") == [] and picked("src/b.rs") == [])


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
    cases += [
        # A run from a cd, the working-directory of a workflow step and a file a
        # program run names are reached; NAMED holds what no lane runs.
        (every.replace("discover -s tools/c\n", "discover -s tools/c\n")
         .replace("(cd tools && python3 -m unittest -q d.test_w)", "(cd tools/d && python3 -m unittest test_w)"), []),
        (every.replace("(cd tools && python3 -m unittest -q d.test_w)", "python3 tools/d/test_w.py"), []),
        (every.replace("(cd tools && python3 -m unittest -q d.test_w)", "python3 tools/d/other.py"), ["tools/d/test_w.py"]),
    ]
    bad = [lanes for lanes, want in cases if [m.split(" ")[0] for m in find(fixture(lanes))] != want]
    root = fixture(every.replace("(cd tools && python3 -m unittest -q d.test_w)", ""))
    (root / "scripts/baselines").mkdir(parents=True)
    (root / NAMED).write_text("tools/d/test_w.py its runner reads it as data\n")
    if find(root) != []:
        bad.append("NAMED holds a file no lane runs")
    (root / NAMED).write_text("tools/d/test_w.py its runner reads it as data\ntools/a/test_x.py stale\n")
    if find(root) != [f"{NAMED}: tools/a/test_x.py is reached now, so its line goes"]:
        bad.append("a line of NAMED for a reached file stays")
    wf = fixture(every.replace("(cd tools && python3 -m unittest -q d.test_w)", ""))
    (wf / ".github/workflows").mkdir(parents=True)
    (wf / ".github/workflows/x.yml").write_text("jobs:\n  a:\n    steps:\n      - name: t\n"
                                                  "        working-directory: tools/d\n        run: python3 -m unittest test_w\n")
    if find(wf) != []:
        bad.append("the working-directory of a workflow step is not read")
    runs = lane_runs(fixture(every))
    if (runs.get("tools/d/test_w.py"), runs.get("tools/c/deep/test_z.py")) != (
            ("module", "tools", "", "d.test_w"), ("top", "", "tools/c", "deep.test_z")):
        bad.append("a suite is not started as its lane starts it")
    if not walk_self_test():
        bad.append("--changed selects the wrong suites")
    if not static_check_self_test():
        bad.append("--changed selects the wrong check scripts of the static run")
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
        gone = DISCOVER.sub(lambda m: "" if joined(m.group(1), m.group(2)) == first else m.group(0), nix)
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
    ap.add_argument("--changed", metavar="BASE", help="run the suites that read a walk or an input changed since BASE")
    args = ap.parse_args()
    if args.self_test:
        failed = self_test() or flake_self_test(real=args.root)
        if not mutant_caught():
            print("tool-suites: a rule that reaches every file passed the self-test")
            failed = 1
        print(f"tool-suites: self-test {'failed' if failed else 'passed'}")
        return failed
    if args.changed:
        return run_changed(args.root, changed(args.root, args.changed), args.changed)
    left = unreached(args.root)
    for f in left:
        print(f"tool-suites: {f}")
    print(f"tool-suites: {len(left)} problem(s) with suites no lane starts ({', '.join(LANES + MORE_LANES)})")
    flake = flake_problems(args.root)
    for p in flake:
        print(f"tool-suites: {p}")
    print(f"tool-suites: {len(flake)} problem(s) in the flake, where static-tree skips what {' and '.join(OWNERS)} run")
    return 1 if left or flake else 0


if __name__ == "__main__":
    sys.exit(main())
