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
"""The files haskell-test carries, as one pack the runner writes out under
its work directory (the format and reader of ruby-test: nonos_ruby.pack
and userland/nonos_ruby/suite/unpack.h): cases.txt, which must be the
list select.py makes of the pinned tree, and for each run line DIR/X.hs
the expected output as DIR/X.stdout, from X.stdout-ws-64 where the test
has one, else X.stdout. With --cases, the case list of the tree instead.

    python3 -m nonos_haskell.pack OUT --tree TREE --suite SUITE [--cases]"""

import argparse
import os
import sys

from nonos_ruby.pack import Refused, pack

from . import select, text


def carried(tree, suite):
    """(name, path) of every file the pack holds."""
    listed = os.path.join(suite, "cases.txt")
    with open(listed, encoding="utf-8") as f:
        if f.read() != select.written(tree):
            raise Refused("cases.txt is not the list select.py makes of the tree: run it again")
        f.seek(0)
        names = select.runs(f.read())
    files = [("cases.txt", listed)]
    for name in names:
        out = text.stdout_of(os.path.join(tree, "testsuite", "tests", name))
        if out is None:
            raise Refused(f"{name} has no expected output in the tree")
        files.append((name[:-3] + ".stdout", out))
    return files


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_haskell.pack", description=__doc__.split("\n\n")[0])
    ap.add_argument("out")
    ap.add_argument("--tree", required=True, help="the GHC tree of the pinned release")
    ap.add_argument("--suite", required=True, help="userland/nonos_haskell/suite")
    ap.add_argument("--cases", action="store_true", help="write the case list of the tree to OUT")
    a = ap.parse_args(argv)
    try:
        if a.cases:
            with open(a.out, "w", encoding="utf-8") as f:
                f.write(select.written(a.tree))
            print(f"nonos_haskell.pack: case list to {a.out}")
            return 0
        files = carried(a.tree, a.suite)
        data = pack(files)
        with open(a.out, "wb") as f:
            f.write(data)
    except (Refused, OSError) as e:
        print(f"nonos_haskell.pack: {e}", file=sys.stderr)
        return 1
    print(f"nonos_haskell.pack: {len(files)} files to {a.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
