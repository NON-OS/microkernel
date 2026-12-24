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
and the NONOS sysroot of nonos/ but its libc++ headers (UNREAD). They go
under llvm/ in the pack. The
amalgamation of --sources and the inputs and expected outputs of --test go
under work/. --sqlite names the OUT of userland/nonos_llvm/sqlite/build.sh,
for NONOS or for the Linux reference: its lib/libtcl8.6.a, lib/libz.a and
include/ go under sqlite/, for testfixture (cc/sqlite.c). The
Linux reference (test/host.sh) carries no toolchain and gives no --carried.
A pack that leaves its run no room under the names the store gives one
owner is refused. Names are sorted, so the same inputs give the same pack."""

import argparse
import os
import sys
from pathlib import Path

from nonos_ruby.pack import pack, safe
from nonos_rustc.prune import names, names_max

# What of the carried layout the runner needs: never the programs, which
# cc-test is itself.
CARRIED = ("bin/x86_64-nonos-user.cfg", "lib/clang", "nonos")
TEST = ("hello.c", "hello.expected", "test.sql", "memory.expected", "file.expected", "link_probe.c")
SQLITE = ("lib/libtcl8.6.a", "lib/libz.a", "include")
# Every file the runner writes out is a name of its own in the store, held
# to NAMES_PER_OWNER, and the headers of libc++ alone are over 1700 names.
# No step compiles C++, so they stay out; libc++.a stays, as the driver
# config links it.
UNREAD = ("llvm/nonos/x86_64/usr/include/c++",)
# The names the run makes beside the pack: the run and tool folders, out/
# and what the steps write there, under 40 counted, with room to spare.
RUN_NAMES = 128
ROOT = Path(__file__).resolve().parents[2]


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
    out = [(n, p) for n, p in out if not any(n == u or n.startswith(u + "/") for u in UNREAD)]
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
    held, most = names(chosen) + RUN_NAMES, names_max(ROOT)
    if held > most:
        raise SystemExit(f"{a.out}: {held} names with the run, over {most}")
    with open(a.out, "wb") as f:
        f.write(pack(chosen))
    print(f"{a.out}: {len(chosen)} files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
