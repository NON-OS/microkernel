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
"""The files cc-test carries, as one pack in the format of nonos_ruby.pack
(the runner writes it out with userland/nonos_ruby/suite/unpack.h):

    python3 -m nonos_llvm.pack OUT [--carried DIR] --sources DIR --test DIR [--sqlite DIR]

DIR of --carried is the layout userland/nonos_llvm/carry.sh made, without
its programs: the driver config of bin/, the resource headers of lib/clang
and the NONOS sysroot of nonos/. They go under llvm/ in the pack. The
amalgamation of --sources and the inputs and expected outputs of --test go
under work/. --sqlite names the OUT of userland/nonos_llvm/sqlite/build.sh,
for NONOS or for the Linux reference: its lib/libtcl8.6.a, lib/libz.a and
include/ go under sqlite/, for testfixture (cc/sqlite.c). The
Linux reference (test/host.sh) carries no toolchain and gives no --carried.
Names are sorted, so the same inputs give the same pack."""

import argparse
import os
import sys

from nonos_ruby.pack import pack, safe

# What of the carried layout the runner needs: never the programs, which
# cc-test is itself.
CARRIED = ("bin/x86_64-nonos-user.cfg", "lib/clang", "nonos")
TEST = ("hello.c", "hello.expected", "test.sql", "memory.expected", "file.expected", "link_probe.c")
SQLITE = ("lib/libtcl8.6.a", "lib/libz.a", "include")


def walk(root, top):
    """(name, path) of every file under root/top, names relative to root."""
    path = os.path.join(root, top)
    if os.path.isfile(path):
        return [(top, path)]
    if not os.path.isdir(path):
        raise SystemExit(f"{path}: not in the carried layout")
    out = []
    for base, dirs, files in os.walk(path):
        dirs.sort()
        for f in sorted(files):
            full = os.path.join(base, f)
            out.append((os.path.relpath(full, root), full))
    return out


def files(carried, sources, test, sqlite=None):
    """The (name, path) pairs of the pack, in order."""
    out = []
    for top in CARRIED if carried else ():
        out += [(f"llvm/{n}", p) for n, p in walk(carried, top)]
    for top in SQLITE if sqlite else ():
        out += [(f"sqlite/{n}", p) for n, p in walk(sqlite, top)]
    for d, names in ((sources, ("sqlite3.c", "sqlite3.h", "sqlite3ext.h", "shell.c")), (test, TEST)):
        out += [(f"work/{n}", os.path.join(d, n)) for n in names]
    for name, path in out:
        if not safe(name) or not os.path.isfile(path):
            raise SystemExit(f"{path}: not a file the pack can carry as {name}")
    return sorted(out)


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_llvm.pack", description=__doc__.split("\n\n")[0])
    ap.add_argument("out")
    ap.add_argument("--carried")
    ap.add_argument("--sources", required=True)
    ap.add_argument("--test", required=True)
    ap.add_argument("--sqlite")
    a = ap.parse_args(argv)
    chosen = files(a.carried, a.sources, a.test, a.sqlite)
    with open(a.out, "wb") as f:
        f.write(pack(chosen))
    print(f"{a.out}: {len(chosen)} files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
