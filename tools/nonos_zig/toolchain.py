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
"""Fetch the Zig tarball pinned for the build machine into a cache,
refused unless its sha256 is the pinned one, and unpack it under OUT, once."""

import os
import shutil
import tarfile

from nonos_rust_musl.tree import fetch

from . import pins


def unpack(tarball, out, name, made="zig"):
    """OUT/NAME from `tarball`, every member inside OUT/NAME; returns the
    path of `made` in it, whose presence says it is unpacked already."""
    root = os.path.join(out, name)
    zig = os.path.join(root, made)
    if os.path.isfile(zig):
        return zig
    part = root + ".part"
    shutil.rmtree(part, ignore_errors=True)
    os.makedirs(part)
    with tarfile.open(tarball) as t:
        for m in t.getmembers():
            inner = m.name.split("/", 1)[1] if "/" in m.name else ""
            if m.name.split("/", 1)[0] != name or not (m.isfile() or m.isdir()):
                raise SystemExit(f"{tarball}: {m.name} is not a file or directory under {name}")
            if not inner:
                continue
            dest = os.path.normpath(os.path.join(part, inner))
            if not dest.startswith(part + os.sep):
                raise SystemExit(f"{tarball}: {m.name} leaves the tree")
            if m.isdir():
                os.makedirs(dest, exist_ok=True)
                continue
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            with t.extractfile(m) as src, open(dest, "wb") as f:
                shutil.copyfileobj(src, f)
            os.chmod(dest, 0o755 if m.mode & 0o111 else 0o644)
    os.rename(part, root)
    return zig


def toolchain(out, cache):
    """The zig program of the release pinned for this build machine,
    fetched and unpacked as needed."""
    name, tarball, url, sha = pins.release()
    os.makedirs(cache, exist_ok=True)
    return unpack(fetch(cache, tarball, url, sha), out, name)


def source(out, cache):
    """The library of the pinned source release, with its tests, fetched and
    unpacked as needed."""
    os.makedirs(cache, exist_ok=True)
    tarball = fetch(cache, pins.SRC_TARBALL, pins.SRC_URL, pins.SRC_SHA256)
    std = unpack(tarball, out, pins.SRC_NAME, "lib/std/std.zig")
    return os.path.dirname(os.path.dirname(std))
