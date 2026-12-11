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
"""The Perl release NONOS builds, and its fetch: the newest release of the
5.42 maintenance series in www.cpan.org/src/5.0, its .tar.xz and the sha256
of the .sha256.txt file published beside it. The tarball is fetched into a
cache, refused unless its sha256 is the pinned one, and unpacked under OUT,
once."""

import os
import shutil
import tarfile

from nonos_rust_musl.tree import fetch

VERSION = "5.42.3"
NAME = f"perl-{VERSION}"
TARBALL = f"{NAME}.tar.xz"
URL = f"https://www.cpan.org/src/5.0/{TARBALL}"
SHA256 = "c9387e1473a1866935cb047ece7c2e0a80767a3acdecb79d4a375f8a95970ddc"

# The file that says an unpacked tree is whole, and of which tarball: the
# last thing written, holding the pinned sha256.
MARK = ".nonos-unpacked"


def whole(root):
    """True when `root` was unpacked to its end from the pinned tarball."""
    try:
        with open(os.path.join(root, MARK), encoding="ascii") as f:
            return f.read().strip() == SHA256
    except (OSError, ValueError):
        return False


def unpack(tarball, out):
    """OUT/NAME from `tarball`, every member inside OUT/NAME; returns the tree."""
    root = os.path.join(out, NAME)
    if whole(root):
        return root
    part = root + ".part"
    shutil.rmtree(part, ignore_errors=True)
    shutil.rmtree(root, ignore_errors=True)
    os.makedirs(part)
    with tarfile.open(tarball) as t:
        for m in t.getmembers():
            top, _, name = m.name.partition("/")
            if top != NAME or not (m.isfile() or m.isdir()):
                raise SystemExit(f"{tarball}: {m.name} is not a file or directory under {NAME}")
            if not name:
                continue
            dest = os.path.normpath(os.path.join(part, name))
            if not dest.startswith(part + os.sep):
                raise SystemExit(f"{tarball}: {m.name} leaves the tree")
            if m.isdir():
                os.makedirs(dest, exist_ok=True)
                continue
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            with t.extractfile(m) as src, open(dest, "wb") as f:
                shutil.copyfileobj(src, f)
            os.chmod(dest, 0o755 if m.mode & 0o111 else 0o644)
            os.utime(dest, (m.mtime, m.mtime))
    if not os.path.isfile(os.path.join(part, "Configure")):
        raise SystemExit(f"{tarball}: no Configure under {NAME}")
    with open(os.path.join(part, MARK), "w", encoding="ascii") as f:
        f.write(SHA256 + "\n")
    os.rename(part, root)
    return root


def source(out, cache):
    """The source tree of the pinned release, fetched and unpacked as needed."""
    os.makedirs(cache, exist_ok=True)
    tarball = fetch(cache, TARBALL, URL, SHA256)
    return unpack(tarball, out)
