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
"""The files rustc-test carries, as one pack in the format of
nonos_ruby.pack, gzipped with no name and no time in its header
(drive/pack.rs inflates and writes it out):

    python3 -m nonos_rustc.pack OUT [--toolchain DIR] --crate DIR --test DIR [--for-nonos ROOT]

DIR of --toolchain is the sysroot carry.sh lays out: std of the triple
rustc runs as and of the NONOS user target, the spec of that target; it
goes under rust/. The ripgrep crate of --crate (its lock, its
vendor directory and the .cargo/config.toml that points cargo at it) goes
under work/rg/, and the inputs and expected outputs of --test under work/.
The Linux reference (test/host.sh) carries no toolchain and the whole
crate; with --for-nonos the crate is cut as prune.py says, for the user
target of ROOT, and the pack refused when it and the build leave no room
under the names the store gives one owner. Names are sorted, so the same
inputs give the same pack."""

import argparse
import gzip
import os
import sys
import tempfile
from pathlib import Path

from nonos_ruby.pack import pack, safe

from . import procmacro, prune

TEST = ("hello.rs", "hello.expected", "search.expected", "count.expected", "fixture", "links")
# What the build of the crate leaves beside it, carried by no pack.
SKIPPED = ("target",)


def walk(root, top, skip=()):
    """(name, path) of every file under root/top, names relative to root,
    the directories of `skip` at its top left out."""
    path = os.path.join(root, top)
    if os.path.isfile(path):
        return [(top, path)]
    if not os.path.isdir(path):
        raise SystemExit(f"{path}: not a file or directory to carry")
    out = []
    for base, dirs, files in os.walk(path):
        dirs[:] = sorted(d for d in dirs if not (base == path and d in skip))
        for f in sorted(files):
            full = os.path.join(base, f)
            out.append((os.path.relpath(full, root), full))
    return out


def files(toolchain, crate, test):
    """The (name, path) pairs of the pack, sorted."""
    out = [(f"rust/{n}", p) for n, p in walk(toolchain, ".")] if toolchain else []
    out += [(f"work/rg/{n}", p) for n, p in walk(crate, ".", SKIPPED)]
    for top in TEST:
        out += [(f"work/{n}", p) for n, p in walk(test, top)]
    out = [(os.path.normpath(n), p) for n, p in out]
    for name, path in out:
        if not safe(name) or not os.path.isfile(path) or os.path.islink(path):
            raise SystemExit(f"{path}: not a file the pack can carry as {name}")
    return sorted(out)


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_rustc.pack", description=__doc__.split("\n\n")[0])
    ap.add_argument("out")
    ap.add_argument("--toolchain")
    ap.add_argument("--crate", required=True)
    ap.add_argument("--test", required=True)
    ap.add_argument("--for-nonos", metavar="ROOT")
    a = ap.parse_args(argv)
    if not a.for_nonos:
        return write(a.out, files(a.toolchain, a.crate, a.test))
    meta = procmacro.metadata(a.crate, Path(a.for_nonos) / "userland/x86_64-nonos-user.json")
    with tempfile.TemporaryDirectory() as tmp:
        crate = Path(tmp) / "rg"
        prune.copy(a.crate, crate, prune.built(meta))
        chosen = files(a.toolchain, crate, a.test)
        held, most = prune.names(chosen) + prune.BUILD_NAMES, prune.names_max(a.for_nonos)
        if held > most:
            raise SystemExit(f"{a.out}: {held} names with the build, over {most}")
        return write(a.out, chosen)


def write(out, chosen):
    """The pack of `chosen` gzipped to `out`."""
    with open(out, "wb") as f, gzip.GzipFile(filename="", mode="wb", fileobj=f, compresslevel=9, mtime=0) as z:
        z.write(pack(chosen))
    print(f"{out}: {len(chosen)} files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
