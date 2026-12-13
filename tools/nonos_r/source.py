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
"""Fetch each archive of pins.py into a cache, refused unless its sha256 is
the pinned one, and unpack every tree under OUT once: files and directories
inside the top directory of each tarball, no link made. The Debian fixes
are applied after: the pcre2 diff and every patch of the curl series, and a
patch that does not apply stops the unpack."""

import os
import shutil
import tarfile

from nonos_rust_musl.tree import fetch

from . import fixes, pins

# The file that says the trees are whole and patched: the last thing
# written, holding the pinned sha256 of every archive in the order of pins.
MARK = ".nonos-unpacked"


def tarball(kind, cache):
    """The cached file of archive `kind`; another sha256 is refused."""
    a = pins.ARCHIVES[kind]
    os.makedirs(cache, exist_ok=True)
    try:
        return str(fetch(cache, a.file, a.url, a.sha256))
    except OSError as e:
        raise SystemExit(f"nonos_r: {a.url} gave no {a.file}: {e}")


def stamp():
    return " ".join(a.sha256 for a in pins.ARCHIVES.values())


def whole(root):
    try:
        with open(os.path.join(root, MARK), encoding="ascii") as f:
            return f.read().strip() == stamp()
    except (OSError, ValueError):
        return False


def extract(tar, top, part):
    """Every member of `tar` under PART/TOP: a file or a directory inside
    TOP; a link listed in pins.PASSED_LINKS is not made, any other refused."""
    base = os.path.join(part, top)
    with tarfile.open(tar) as t:
        for m in t.getmembers():
            first = m.name.split("/", 1)[0]
            dest = os.path.normpath(os.path.join(part, m.name))
            if first != top or not (dest == base or dest.startswith(base + os.sep)):
                raise SystemExit(f"{tar}: {m.name} leaves {top}")
            if m.issym() and m.name in pins.PASSED_LINKS:
                continue
            if not (m.isfile() or m.isdir()):
                raise SystemExit(f"{tar}: {m.name} is not a file or a directory")
            if m.isdir():
                os.makedirs(dest, exist_ok=True)
                continue
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            with t.extractfile(m) as data, open(dest, "wb") as f:
                shutil.copyfileobj(data, f)
            os.chmod(dest, 0o755 if m.mode & 0o111 else 0o644)
            # The times of the release: no generated file (configure) may
            # look older than its source.
            os.utime(dest, (m.mtime, m.mtime))


def unpack(tars, diff, out):
    """OUT/src with every tree of pins.TREES, patched; returns it."""
    root = os.path.join(out, "src")
    if whole(root):
        return root
    part = root + ".part"
    shutil.rmtree(part, ignore_errors=True)
    shutil.rmtree(root, ignore_errors=True)
    os.makedirs(part)
    for kind, tar in zip(pins.TREES, tars):
        extract(tar, pins.ARCHIVES[kind].top, part)
    fixes.apply(part, diff)
    for need in (f"{pins.NAME}/configure", f"{pins.NAME}/tests/Makefile.common"):
        if not os.path.exists(os.path.join(part, need)):
            raise SystemExit(f"nonos_r: no {need}")
    with open(os.path.join(part, MARK), "w", encoding="ascii") as f:
        f.write(stamp() + "\n")
    os.rename(part, root)
    return root


def source(out, cache):
    """The patched trees of every pin, fetched as needed."""
    tars = [tarball(k, cache) for k in pins.TREES]
    return unpack(tars, tarball("pcre2-diff", cache), out)
