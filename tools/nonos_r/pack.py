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
"""The files r-test carries, as one pack in the format of
tools/nonos_ruby/pack.py that the runner writes out under /tmp/r-test.

    python3 -m nonos_r.pack OUT --tree TREE --cases CASES [--home HOME]

TREE is an R tree whose tests/ holds isas-tests.R (the host R makes it);
the regular files of tests/ are carried under tests/, the case list as
cases.txt. HOME is the built R_HOME (library, etc, share and the files of
doc, whose COPYING and KEYWORDS.db the cases read), carried under R/ with
no manuals, demos or translations; the help pages stay, as example()
reads them (eval-etc.R). The host run reads its own R_HOME and
carries none."""

import argparse
import os
import sys

from nonos_ruby.carry import Refused
from nonos_ruby.pack import pack

from . import select

HOME_PARTS = ("library", "etc", "share")
# R knows a time zone only by the file of it here (--with-internal-tzcode).
ZONE = "share/zoneinfo/UTC"
# Directories of an installed package r-test never reads.
LEFT_OUT = frozenset(("html", "doc", "demo", "po", "translations"))


def walk(top, prefix):
    """(name, path) of every regular file under TOP, in a sorted order;
    a link is refused, a directory of LEFT_OUT passed over."""
    out = []
    for d, dirs, files in os.walk(top):
        dirs[:] = sorted(x for x in dirs if x not in LEFT_OUT)
        for f in sorted(files):
            path = os.path.join(d, f)
            if os.path.islink(path) or not os.path.isfile(path):
                raise Refused(f"{path} is not a regular file")
            out.append((prefix + os.path.relpath(path, top).replace(os.sep, "/"), path))
        for x in dirs:
            if os.path.islink(os.path.join(d, x)):
                raise Refused(f"{os.path.join(d, x)} is a link")
    return out


def carried(tree, cases, home=None):
    """The (name, path) pairs of the pack; a run file not in TREE refuses it."""
    tests = os.path.join(tree, "tests")
    with open(cases, encoding="utf-8") as f:
        runs = [r[1] for r in select.parse(f.read()) if r[0] == "run"]
    for name in runs:
        if not os.path.isfile(os.path.join(tests, name)):
            raise Refused(f"no tests/{name} in {tree}")
    files = [("cases.txt", cases)]
    for f in sorted(os.listdir(tests)):
        path = os.path.join(tests, f)
        if os.path.isfile(path) and not os.path.islink(path):
            files.append((f"tests/{f}", path))
    for part in HOME_PARTS if home else ():
        if not os.path.isdir(os.path.join(home, part)):
            raise Refused(f"no {part} in the R_HOME {home}")
        files += walk(os.path.join(home, part), f"R/{part}/")
    if home and not os.path.isfile(os.path.join(home, ZONE)):
        raise Refused(f"no {ZONE} in the R_HOME {home}")
    doc = os.path.join(home, "doc") if home else None
    for f in sorted(os.listdir(doc)) if doc else ():
        path = os.path.join(doc, f)
        if os.path.isfile(path) and not os.path.islink(path) and not f.startswith("Makefile"):
            files.append((f"R/doc/{f}", path))
    return files


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_r.pack", description=__doc__.split("\n\n")[0])
    ap.add_argument("out")
    ap.add_argument("--tree", required=True, help="the R tree whose tests/ is carried")
    ap.add_argument("--cases", required=True, help="userland/nonos_r/suite/cases.txt")
    ap.add_argument("--home", help="the R_HOME carried under R/")
    a = ap.parse_args(argv)
    try:
        files = carried(a.tree, a.cases, a.home)
        with open(a.out, "wb") as f:
            f.write(pack(files))
    except (Refused, OSError) as e:
        print(f"nonos_r.pack: {e}", file=sys.stderr)
        return 1
    print(f"nonos_r.pack: {len(files)} files to {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
