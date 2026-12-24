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
"""lay NAME SRC OUT: the tree of the toolchain NAME, from what its recipe
built in SRC, under the new directory OUT, then checked as `check` checks
it. check NAME TREE: what the packer would ship and vfs serve, or the
first fault. Each prints `tree NAME files N bytes B longest L`, L the
longest served path."""

import argparse
import sys

from . import go, llvm, python, rules, rust

KINDS = {m.NAME: m for m in (go, llvm, python, rust)}


def needs(name, tree):
    """The files the tree of `name` must hold; a laid python tree names its
    version by its one lib/python3.X directory."""
    if name == python.NAME:
        return python.needs(python.laid(tree))
    return KINDS[name].NEEDS


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_toolchain_trees", description=__doc__.splitlines()[0])
    sub = ap.add_subparsers(dest="verb", required=True)
    lay = sub.add_parser("lay")
    lay.add_argument("name", choices=sorted(KINDS))
    lay.add_argument("src")
    lay.add_argument("out")
    check = sub.add_parser("check")
    check.add_argument("name", choices=sorted(KINDS))
    check.add_argument("tree")
    a = ap.parse_args(argv)
    try:
        if a.verb == "lay":
            KINDS[a.name].lay(a.src, a.out)
            tree = a.out
        else:
            tree = a.tree
        files, size, longest = rules.check(a.name, tree, needs(a.name, tree))
    except (rules.Refused, OSError) as e:
        print(f"nonos_toolchain_trees: {a.name}: {e}", file=sys.stderr)
        return 1
    print(f"tree {a.name} files {files} bytes {size} longest {longest}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
