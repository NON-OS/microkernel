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
"""Fetch the pinned Elixir tarball into a cache, refused unless its sha256
is the pinned one, and unpack it under OUT, once: files and directories
alone, every member under the one top directory pins.NAME, and a tree
whose VERSION file names another release is refused."""

import os
import shutil
import tarfile

from nonos_rust_musl.tree import fetch

from . import pins

# The file that says an unpacked tree is whole, and of which tarball: the
# last thing written, holding the pinned sha256.
MARK = ".nonos-unpacked"


def whole(root):
    """True when `root` was unpacked to its end from the pinned tarball."""
    try:
        with open(os.path.join(root, MARK), encoding="ascii") as f:
            return f.read().strip() == pins.SHA256
    except (OSError, ValueError):
        return False


def member(t, m, part, tarball):
    """Write one member of the tarball under `part`."""
    top, _, name = m.name.partition("/")
    if top != pins.NAME or not (m.isfile() or m.isdir()):
        raise SystemExit(f"{tarball}: {m.name} is not a file or directory under {pins.NAME}")
    if not name:
        return
    dest = os.path.normpath(os.path.join(part, name))
    if not dest.startswith(part + os.sep):
        raise SystemExit(f"{tarball}: {m.name} leaves the tree")
    if m.isdir():
        os.makedirs(dest, exist_ok=True)
        return
    os.makedirs(os.path.dirname(dest), exist_ok=True)
    with t.extractfile(m) as src, open(dest, "wb") as f:
        shutil.copyfileobj(src, f)
    os.chmod(dest, 0o755 if m.mode & 0o111 else 0o644)
    os.utime(dest, (m.mtime, m.mtime))


def unpack(tarball, out):
    """OUT/NAME from `tarball`, every member inside OUT/NAME; returns the tree."""
    root = os.path.join(out, pins.NAME)
    if whole(root):
        return root
    part = root + ".part"
    shutil.rmtree(part, ignore_errors=True)
    shutil.rmtree(root, ignore_errors=True)
    os.makedirs(part)
    with tarfile.open(tarball) as t:
        for m in t.getmembers():
            member(t, m, part, tarball)
    try:
        with open(os.path.join(part, "VERSION"), encoding="ascii") as f:
            version = f.read().strip()
    except (OSError, ValueError):
        version = None
    if version != pins.VERSION:
        raise SystemExit(f"{tarball}: VERSION is {version}, not {pins.VERSION}")
    with open(os.path.join(part, MARK), "w", encoding="ascii") as f:
        f.write(pins.SHA256 + "\n")
    os.rename(part, root)
    return root


def tarball(cache):
    """The pinned tarball in `cache`, from the first place of pins.URLS that
    answers; a file with another sha256 is refused."""
    errors = []
    for url in pins.URLS:
        try:
            return fetch(cache, pins.TARBALL, url, pins.SHA256)
        except OSError as e:
            errors.append(f"{url}: {e}")
    raise SystemExit("nonos_elixir: no place gave " + pins.TARBALL + ": " + "; ".join(errors))


def source(out, cache):
    """The source tree of the pinned release, fetched and unpacked as needed."""
    os.makedirs(cache, exist_ok=True)
    return unpack(tarball(cache), out)
