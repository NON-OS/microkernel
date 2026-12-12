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
"""The pinned Rust source and ripgrep crate, fetched into a cache and
refused unless each sha256 is the pinned one; the source unpacked once
without the trees no step reads (pins.RUSTC_SRC_SKIP), members held inside
the tree (the data filter of tarfile)."""

import shutil
import tarfile
from pathlib import Path

from nonos_rust_musl.tree import fetch

from . import pins


def rustc_src(cache):
    """The path of the pinned rustc-src tarball in `cache`."""
    return fetch(cache, pins.RUSTC_SRC_TARBALL, pins.RUSTC_SRC_URL, pins.RUSTC_SRC_SHA256)


def ripgrep(cache):
    """The path of the pinned ripgrep crate in `cache`."""
    return fetch(cache, pins.RIPGREP_CRATE, pins.RIPGREP_URL, pins.RIPGREP_SHA256)


def kept(name):
    """The path inside the tree of the member `name`, or None when the
    build reads nothing of it."""
    top, _, rest = name.partition("/")
    if top != pins.RUSTC_SRC or not rest:
        return None
    if any(rest == s or rest.startswith(s + "/") for s in pins.RUSTC_SRC_SKIP):
        return None
    return rest


def unpack(tarball, out, top, keep):
    """OUT/src from the members of `tarball` that `keep` names a path for,
    marked by `top` once whole; a tree already marked is kept."""
    root = Path(out) / "src"
    mark = root / ".nonos-unpacked"
    if mark.is_file() and mark.read_text().strip() == top:
        return root
    part = Path(out) / "src.part"
    shutil.rmtree(part, ignore_errors=True)
    shutil.rmtree(root, ignore_errors=True)
    part.mkdir(parents=True)
    with tarfile.open(tarball) as t:
        for m in t:
            rest = keep(m.name)
            if rest is None:
                continue
            m.name = rest
            t.extract(m, part, filter="data")
    (part / ".nonos-unpacked").write_text(top + "\n")
    part.rename(root)
    return root


def in_crate(name):
    """The path inside the crate of the member `name` of the .crate file."""
    top, _, rest = name.partition("/")
    return rest or None if top == f"ripgrep-{pins.RIPGREP_VERSION}" else None


def crate(tarball, out, root):
    """The ripgrep crate unpacked as OUT/src, with the lock the tree under
    `root` keeps for it in place of its own."""
    src = unpack(tarball, out, pins.RIPGREP_SHA256, in_crate)
    shutil.copyfile(Path(root) / pins.RIPGREP_LOCK, src / "Cargo.lock")
    return src
