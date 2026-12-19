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
"""The crate rustc-test carries, cut to what a build for NONOS reads.

Every file rustc-test writes is a name of its own in the store, held to
NAMES_PER_OWNER (userland/capsule_vfs/src/store/fdtable/budget.rs), and the
vendored crates of ripgrep are over 3500 names. A vendored crate the build
for the target never compiles keeps its Cargo.toml, which cargo resolves
with, and its .cargo-checksum.json unchanged, which drive/vendor.rs holds to
the lock; cargo reads no other file of a package it does not build. It
still looks for the source of a target it has to infer, so a manifest that
names no [lib], as cargo publish names it, is carried whole. A crate
it compiles leaves out its tests, benches and examples, and their entries in
its checksum file, so cargo still checks every file that is carried."""

import json
import os
import re
import shutil
from pathlib import Path

from . import procmacro

UNREAD = ("tests", "benches", "examples")
KEPT = ("Cargo.toml", ".cargo-checksum.json")
TYPES = "userland/capsule_vfs/src/store/fdtable/types.rs"
# The names a build of ripgrep writes under target/, 464 measured, and the
# directories the runner makes.
BUILD_NAMES = 512


def built(meta):
    """vendor/NAME-VERSION of each package from a registry the build of
    `meta` takes; the root and any other local package are not vendored."""
    packages = {p["id"]: p for p in meta["packages"]}
    taken = (packages[i] for i in procmacro.reachable(meta))
    return {f'{p["name"]}-{p["version"]}' for p in taken if p["source"]}


def top(src, names):
    """An ignore for shutil.copytree: `names` at the top of `src` alone."""
    return lambda d, _: names if Path(d) == Path(src) else ()


def copy(crate, out, keep):
    """`crate` copied to `out`, its vendor/ cut to `keep` as the module
    says; refused when a crate of `keep` is not vendored."""
    vendor = Path(crate) / "vendor"
    missing = sorted(keep - set(os.listdir(vendor)))
    if missing:
        raise SystemExit(f"{vendor}: not vendored: {', '.join(missing)}")
    shutil.copytree(crate, out, symlinks=True, ignore=top(crate, ("vendor", "target")))
    for name in sorted(os.listdir(vendor)):
        src, dst = vendor / name, Path(out) / "vendor" / name
        if name not in keep and "\n[lib]\n" in (src / KEPT[0]).read_text():
            dst.mkdir(parents=True)
            for f in KEPT:
                shutil.copyfile(src / f, dst / f)
            continue
        if name not in keep:
            shutil.copytree(src, dst, symlinks=True)
            continue
        shutil.copytree(src, dst, symlinks=True, ignore=top(src, UNREAD))
        sums = json.loads((src / KEPT[1]).read_text())
        sums["files"] = {f: s for f, s in sums["files"].items() if f.split("/")[0] not in UNREAD}
        (dst / KEPT[1]).write_text(json.dumps(sums, sort_keys=True, separators=(",", ":")))


def names_max(root):
    """NAMES_PER_OWNER, MAX_FILES / 4 as types.rs under `root` gives it."""
    m = re.search(r"const MAX_FILES: usize = ([0-9_]+);", (Path(root) / TYPES).read_text())
    if not m:
        raise SystemExit(f"{TYPES}: no MAX_FILES of the expected form")
    return int(m.group(1).replace("_", "")) // 4


def names(files):
    """The names `files` (pack names) make in the store: each file and each
    directory above it once."""
    dirs = {str(Path(n).parent) for n, _ in files}
    dirs |= {str(p) for d in dirs for p in Path(d).parents}
    return len(files) + len(dirs - {"."})
