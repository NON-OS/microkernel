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
"""Fetch a pinned source tarball into a cache, refused unless its sha256 is
the pinned one, and unpack it under OUT: all of it, or only the parts
named, each once."""

import os
import shutil
import tarfile

from nonos_rust_musl.tree import fetch

STAMP = ".nonos-unpacked"
ALL = "*"


def done(root):
    """The parts already unpacked under `root`."""
    try:
        with open(os.path.join(root, STAMP)) as f:
            return set(f.read().split())
    except OSError:
        return set()


def wanted(name, parts):
    return not parts or any(name == p or name.startswith(p + "/") for p in parts)


def unpack(tarball, out, src, parts=()):
    """OUT/NAME from `tarball`: every member under one of `parts` (all of it
    when none is named), each inside OUT/NAME. Returns OUT/NAME."""
    root = os.path.abspath(os.path.join(out, src.name))
    have = done(root)
    if ALL in have or (parts and set(parts) <= have):
        return root
    os.makedirs(root, exist_ok=True)
    with tarfile.open(tarball) as t:
        for m in t:
            top, _, name = m.name.partition("/")
            if top != src.name or not (m.isfile() or m.isdir()):
                raise SystemExit(f"{tarball}: {m.name} is not a file or directory under {src.name}")
            dest = os.path.normpath(os.path.join(root, name))
            if name and not dest.startswith(root + os.sep):
                raise SystemExit(f"{tarball}: {m.name} leaves the tree")
            if not name or not wanted(name, parts):
                continue
            if m.isdir():
                os.makedirs(dest, exist_ok=True)
                continue
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            with t.extractfile(m) as data, open(dest, "wb") as f:
                shutil.copyfileobj(data, f)
            os.chmod(dest, 0o755 if m.mode & 0o111 else 0o644)
    with open(os.path.join(root, STAMP), "w") as f:
        f.write("\n".join(sorted(have | set(parts or [ALL]))) + "\n")
    return root


def tree(src, out, cache, parts=()):
    """The unpacked tree of the pinned source `src`, fetched and unpacked as needed."""
    os.makedirs(cache, exist_ok=True)
    return unpack(fetch(cache, src.tarball, src.url, src.sha256), out, src, parts)
