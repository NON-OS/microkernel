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
"""The case list of haskell-test: the tests of four should_run directories
of the testsuite of the pinned release, each entry of their all.T files
either a run line, a test built into the program as one module and run as
one case, or a skip line with the reason it is left out.

    python3 -m nonos_haskell.select TREE     print the list (cases.txt)"""

import os
import re
import sys

from . import setup, text

DIRS = ("numeric/should_run", "array/should_run", "concurrent/should_run", "codeGen/should_run")
ENTRY = re.compile(r"^test\(\s*'([^']+)'")
WHOLE = re.compile(r"^test\(\s*'([^']+)'\s*,\s*(.*?)\s*,\s*(\w+)\s*,\s*\[(.*)\]\s*\)\s*$")
# The flags a test may ask for, as the OPTIONS_GHC of its module; `opts`
# is the -msse2 of i386 alone, empty on x86_64; the program is of the
# threaded runtime already.
FLAGS = {"''": "", "opts": "", "'-O'": "-O", "'-O2'": "-O2", "'-fobject-code'": "-fobject-code",
         "'-O -threaded'": "-O"}
WHY_MAX = 111
HEAD = """# The cases of haskell-test (tools/nonos_haskell/select.py made this list):
#   run NAME           a test of testsuite/tests, a module of the program
#   skip NAME REASON   a test haskell-test leaves out, with the reason
"""


def entry(tests, d, line):
    """(name, flags, None) of a run, or (name, None, why) of a skip."""
    name = ENTRY.match(line).group(1)
    path = f"{d}/{name}.hs"
    m = WHOLE.match(line)
    if not m:
        return path, None, "its all.T entry is not one line"
    _, set_up, fn, args = m.groups()
    if fn != "compile_and_run":
        return path, None, f"a {fn} test, not one program"
    if args.strip() not in FLAGS:
        return path, None, f"asks for the flags {args.strip()}"
    why = setup.why_not(set_up) or text.why_not(os.path.join(tests, path))
    return path, (None if why else FLAGS[args.strip()]), why


def choose(tree):
    """Every entry of the four directories, in the order of the files."""
    tests = os.path.join(tree, "testsuite", "tests")
    out, seen = [], set()
    for d in DIRS:
        with open(os.path.join(tests, d, "all.T"), encoding="utf-8") as f:
            for line in f:
                if not ENTRY.match(line):
                    continue
                name, flags, why = entry(tests, d, line.rstrip("\n"))
                if name in seen:
                    raise SystemExit(f"nonos_haskell: {name} is listed twice")
                seen.add(name)
                if why and len(why) > WHY_MAX:
                    why = why[:WHY_MAX - 3] + "..."
                out.append((name, flags, why))
    return out


def written(tree):
    """The text of cases.txt for the tree."""
    lines = [f"run {n}" if why is None else f"skip {n} {why}" for n, _, why in choose(tree)]
    return HEAD + "\n".join(lines) + "\n"


def runs(listed):
    """The names of the run lines of a written list, in order."""
    return [line[4:] for line in listed.splitlines() if line.startswith("run ")]


if __name__ == "__main__":
    sys.stdout.write(written(sys.argv[1]))
