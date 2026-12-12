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
"""The Erlang/OTP release NONOS builds, and its fetch: the newest release
of OTP 28, otp_src_VERSION.tar.gz of the release page of erlang/otp on
github.com, held to the sha256 that the SHA256.txt published beside it
names. The tarball is fetched into a cache, refused unless its sha256 is
the pinned one, and unpacked under OUT, once. The 22 links of the tarball,
all under the documentation and the tests of other applications, are left
out; a link that names a path outside the tree refuses the tarball."""

import os
import posixpath
import shutil
import tarfile

from nonos_rust_musl.tree import fetch

# The name of the tree the tarball unpacks to, and the release it is of.
NAME = "otp_src_28.5.0.10"
VERSION = NAME.removeprefix("otp_src_")
TARBALL = f"{NAME}.tar.gz"
URL = f"https://github.com/erlang/otp/releases/download/OTP-{VERSION}/{TARBALL}"
SHA256 = "b90f92a1be8a55b0c8ce02080ca76350214513817ee9f83e20a5a4c7f03bfe39"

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


def inside(name, link):
    """True when the link `name` -> `link` names a path inside the tree."""
    if link.startswith("/"):
        return False
    target = posixpath.normpath(posixpath.join(posixpath.dirname(name), link))
    return target != ".." and not target.startswith("../")


def member(t, m, part):
    """Write one member of the tarball under `part`; False for a link left out."""
    top, _, name = m.name.partition("/")
    if top != NAME or not (m.isfile() or m.isdir() or m.issym()):
        raise SystemExit(f"{m.name} is not a file, directory or link under {NAME}")
    if not name:
        return True
    dest = os.path.normpath(os.path.join(part, name))
    if not dest.startswith(part + os.sep):
        raise SystemExit(f"{m.name} leaves the tree")
    if m.issym():
        if not inside(name, m.linkname):
            raise SystemExit(f"{m.name} links outside the tree")
        return False
    if m.isdir():
        os.makedirs(dest, exist_ok=True)
        return True
    os.makedirs(os.path.dirname(dest), exist_ok=True)
    with t.extractfile(m) as src, open(dest, "wb") as f:
        shutil.copyfileobj(src, f)
    os.chmod(dest, 0o755 if m.mode & 0o111 else 0o644)
    os.utime(dest, (m.mtime, m.mtime))
    return True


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
            member(t, m, part)
    if not os.path.isfile(os.path.join(part, "otp_build")):
        raise SystemExit(f"{tarball}: no otp_build under {NAME}")
    with open(os.path.join(part, MARK), "w", encoding="ascii") as f:
        f.write(SHA256 + "\n")
    os.rename(part, root)
    return root


def source(out, cache):
    """The source tree of the pinned release, fetched and unpacked as needed."""
    os.makedirs(cache, exist_ok=True)
    tarball = fetch(cache, TARBALL, URL, SHA256)
    return unpack(tarball, out)
