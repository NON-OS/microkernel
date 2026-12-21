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
    python3 -m nonos_llvm fetch NAME CACHE    the checked path of sqlite-src, tcl or zlib
    python3 -m nonos_llvm sqlite-args LOG RELEASE BUILD
                                              the arguments of testfixture on the drive
    python3 -m nonos_llvm size ROOT [--tool NAME=FILE]... [NAME=FILE]...
                                              each stripped FILE against ELF_MAX,
                                              a tool against the bounds of span.py
size exits 3 when a program is over its bound, so a build says so and goes
on with what does not need it loaded."""

import argparse
import os
import sys

from . import size, source, span, sqlite_args


def named(ap, arg):
    """(NAME, FILE) of a NAME=FILE argument."""
    name, sep, path = arg.partition("=")
    if not sep or not name:
        ap.error(f"{arg}: not NAME=FILE")
    return name, path


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_llvm", description=__doc__.split("\n\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    u = sub.add_parser("llvm")
    u.add_argument("cache")
    u.add_argument("out")
    s = sub.add_parser("sqlite")
    s.add_argument("cache")
    s.add_argument("out")
    f = sub.add_parser("fetch")
    f.add_argument("name", choices=sorted(source.FETCHED))
    f.add_argument("cache")
    g = sub.add_parser("sqlite-args")
    g.add_argument("log")
    g.add_argument("release")
    g.add_argument("build")
    z = sub.add_parser("size")
    z.add_argument("root")
    z.add_argument("--tool", action="append", default=[])
    z.add_argument("files", nargs="*")
    a = ap.parse_args(argv)
    if a.cmd == "llvm":
        print(os.path.abspath(source.unpack(source.llvm(a.cache), a.out)))
        return 0
    if a.cmd == "fetch":
        print(os.path.abspath(source.FETCHED[a.name](a.cache)))
        return 0
    if a.cmd == "sqlite-args":
        sys.stdout.write(sqlite_args.text(a.log, a.release, a.build))
        return 0
    if a.cmd == "sqlite":
        source.amalgamation(source.sqlite_zip(a.cache), a.out)
        print(os.path.abspath(a.out))
        return 0
    if not a.tool and not a.files:
        ap.error("size: no NAME=FILE")
    tools, pairs = ([named(ap, f) for f in fs] for fs in (a.tool, a.files))
    out, over = size.lines([(n, os.path.getsize(p)) for n, p in pairs], size.elf_max(a.root))
    big, tool_over = span.lines(tools, a.root)
    print("\n".join(big + out))
    return 3 if over or tool_over else 0


if __name__ == "__main__":
    sys.exit(main())
