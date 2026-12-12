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
"""Fetch a pinned archive of pins.py into a cache, refused unless its
sha256 is the pinned one, and unpack the source and testsuite tarballs of
the release into one tree under OUT, once: files, directories and hard
links between files of the tree, nothing that leaves it."""

import os
import shutil
import tarfile

from nonos_rust_musl.tree import fetch

from . import pins

# The file that says a tree is whole, and of which tarballs: the last thing
# written, holding their pinned sha256 in the order of TREE.
MARK = ".nonos-unpacked"
TREE = ("src", "testsuite")


def tarball(kind, cache):
    """The cached file of archive `kind`; another sha256 is refused."""
    a = pins.ARCHIVES[kind]
    os.makedirs(cache, exist_ok=True)
    try:
        return str(fetch(cache, a.file, a.url, a.sha256))
    except OSError as e:
        raise SystemExit(f"nonos_haskell: {a.url} gave no {a.file}: {e}")


def stamp():
    return " ".join(pins.ARCHIVES[k].sha256 for k in TREE)


def whole(root):
    """True when `root` holds both tarballs, unpacked to their end."""
    try:
        with open(os.path.join(root, MARK), encoding="ascii") as f:
            return f.read().strip() == stamp()
    except (OSError, ValueError):
        return False


def inside(part, tar, name, what):
    """PART/NAME, refused if it leaves PART."""
    dest = os.path.normpath(os.path.join(part, name))
    if not dest.startswith(part + os.sep):
        raise SystemExit(f"{tar}: {what} leaves the tree")
    return dest


def extract(tar, part):
    """Every member of `tar` into `part`, each a file, a directory or a hard
    link to a file before it, under NAME; a symbolic link is refused."""
    with tarfile.open(tar) as t:
        for m in t.getmembers():
            top, _, name = m.name.partition("/")
            if top != pins.NAME or not (m.isfile() or m.isdir() or m.islnk()):
                raise SystemExit(f"{tar}: {m.name} is not a file, directory or hard link under {pins.NAME}")
            if not name:
                continue
            dest = inside(part, tar, name, m.name)
            if m.isdir():
                os.makedirs(dest, exist_ok=True)
                continue
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            if m.islnk():
                # The release links a file of the Cabal tests to another:
                # a copy of the file the link names, already written.
                ltop, _, lname = m.linkname.partition("/")
                src = inside(part, tar, lname, m.linkname) if ltop == pins.NAME else ""
                if not os.path.isfile(src):
                    raise SystemExit(f"{tar}: {m.name} links to {m.linkname}, no file before it")
                shutil.copyfile(src, dest)
            else:
                with t.extractfile(m) as data, open(dest, "wb") as f:
                    shutil.copyfileobj(data, f)
            os.chmod(dest, 0o755 if m.mode & 0o111 else 0o644)
            # The times of the release: no generated file (configure, the
            # parsers) may look older than its source.
            os.utime(dest, (m.mtime, m.mtime))


def unpack(tars, out):
    """OUT/NAME from the source and testsuite tarballs; returns the tree."""
    root = os.path.join(out, pins.NAME)
    if whole(root):
        return root
    part = root + ".part"
    shutil.rmtree(part, ignore_errors=True)
    shutil.rmtree(root, ignore_errors=True)
    os.makedirs(part)
    for tar in tars:
        extract(tar, part)
    for need in ("configure", "rts/configure", "testsuite/tests"):
        if not os.path.exists(os.path.join(part, need)):
            raise SystemExit(f"nonos_haskell: no {need} under {pins.NAME}")
    with open(os.path.join(part, MARK), "w", encoding="ascii") as f:
        f.write(stamp() + "\n")
    os.rename(part, root)
    return root


def source(out, cache):
    """The tree of the pinned release with its testsuite, fetched as needed."""
    return unpack([tarball(k, cache) for k in TREE], out)
