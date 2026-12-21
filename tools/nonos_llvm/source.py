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
"""The pinned LLVM tarball, SQLite amalgamation, SQLite source, Tcl and
zlib, fetched into a cache and refused unless each sha256 is the pinned
one; the trees of the tarball the build reads unpacked once, and the
amalgamation files taken out of the zip by name, nothing else."""

import shutil
import tarfile
import zipfile
from pathlib import Path

from nonos_rust_musl.tree import fetch

from . import pins


def llvm(cache):
    """The path of the pinned LLVM tarball in `cache`."""
    return fetch(cache, pins.LLVM_TARBALL, pins.LLVM_URL, pins.LLVM_SHA256)


def sqlite_zip(cache):
    """The path of the pinned amalgamation zip in `cache`."""
    return fetch(cache, pins.SQLITE_ZIP, pins.SQLITE_URL, pins.SQLITE_SHA256)


def sqlite_src(cache):
    """The path of the pinned SQLite source zip in `cache`."""
    return fetch(cache, pins.SQLITE_SRC_ZIP, pins.SQLITE_SRC_URL, pins.SQLITE_SRC_SHA256)


def tcl(cache):
    """The path of the pinned Tcl tarball in `cache`."""
    return fetch(cache, pins.TCL_TARBALL, pins.TCL_URL, pins.TCL_SHA256)


def zlib(cache):
    """The path of the pinned zlib tarball in `cache`."""
    return fetch(cache, pins.ZLIB_TARBALL, pins.ZLIB_URL, pins.ZLIB_SHA256)


FETCHED = {"sqlite-src": sqlite_src, "tcl": tcl, "zlib": zlib}


def amalgamation(archive, out):
    """Write the files of SQLITE_FILES from `archive` into `out`; each must
    be a member SQLITE_NAME/<file> exactly once. Returns the paths."""
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    written = []
    with zipfile.ZipFile(archive) as z:
        names = z.namelist()
        for f in pins.SQLITE_FILES:
            member = f"{pins.SQLITE_NAME}/{f}"
            if names.count(member) != 1:
                raise SystemExit(f"{archive}: {member} is not one member of the zip")
            dest = out / f
            dest.write_bytes(z.read(member))
            written.append(dest)
    return written


def kept(name):
    """Whether the tarball member `name` is one the cross build reads."""
    top, _, rest = name.partition("/")
    if top != pins.LLVM_NAME or not rest:
        return False
    inside = any(rest == t or rest.startswith(t + "/") for t in pins.LLVM_TREES)
    return inside and not any(rest == s or rest.startswith(s + "/") for s in pins.LLVM_SKIP)


def unpack(tarball, out):
    """OUT/src from the trees of `tarball` the build reads, members held
    inside it (the data filter of tarfile); a whole tree is kept, marked by
    the pinned sha256 written last. Returns the tree."""
    root = Path(out) / "src"
    mark = root / ".nonos-unpacked"
    if mark.is_file() and mark.read_text().strip() == pins.LLVM_SHA256:
        return root
    part = Path(out) / "src.part"
    shutil.rmtree(part, ignore_errors=True)
    shutil.rmtree(root, ignore_errors=True)
    part.mkdir(parents=True)
    with tarfile.open(tarball) as t:
        for m in t:
            if not kept(m.name):
                continue
            m.name = m.name.partition("/")[2]
            t.extract(m, part, filter="data")
    (part / ".nonos-unpacked").write_text(pins.LLVM_SHA256 + "\n")
    part.rename(root)
    return root
