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
"""The pinned inputs of userland/nonos_llvm and the size of its programs.

    python3 -m nonos_llvm llvm CACHE OUT      the checked tarball unpacked, OUT/src
    python3 -m nonos_llvm sqlite CACHE OUT    the amalgamation files in OUT
    python3 -m nonos_llvm size ROOT NAME=FILE...
                                              each stripped FILE against ELF_MAX
size exits 3 when a program is over the bound, so a build says so and goes
on with what does not need it loaded."""

import argparse
import os
import sys

from . import size, source


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_llvm", description=__doc__.split("\n\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    u = sub.add_parser("llvm")
    u.add_argument("cache")
    u.add_argument("out")
    s = sub.add_parser("sqlite")
    s.add_argument("cache")
    s.add_argument("out")
    z = sub.add_parser("size")
    z.add_argument("root")
    z.add_argument("files", nargs="+")
    a = ap.parse_args(argv)
    if a.cmd == "llvm":
        print(os.path.abspath(source.unpack(source.llvm(a.cache), a.out)))
        return 0
    if a.cmd == "sqlite":
        source.amalgamation(source.sqlite_zip(a.cache), a.out)
        print(os.path.abspath(a.out))
        return 0
    pairs = []
    for f in a.files:
        name, sep, path = f.partition("=")
        if not sep or not name:
            ap.error(f"{f}: not NAME=FILE")
        pairs.append((name, os.path.getsize(path)))
    out, over = size.lines(pairs, size.elf_max(a.root))
    print("\n".join(out))
    return 3 if over else 0


if __name__ == "__main__":
    sys.exit(main())
