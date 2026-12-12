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
"""Fetch a pinned tarball into a cache, refused unless its sha256 is the
pinned one, and unpack it under OUT, once, every member inside its tree."""

import os
import shutil
import tarfile

from nonos_rust_musl.tree import fetch

from . import pins


def _inside(part, dest, link):
    """Whether the link at `dest` names a path inside `part`."""
    target = os.path.normpath(os.path.join(os.path.dirname(dest), link))
    return not os.path.isabs(link) and target.startswith(part + os.sep)


def unpack(tarball, out, name, links=False):
    """OUT/NAME from `tarball`: files and directories under NAME alone, and,
    with `links`, symbolic links that stay inside it. Returns OUT/NAME."""
    root = os.path.join(out, name)
    if os.path.isdir(root):
        return root
    part = root + ".part"
    shutil.rmtree(part, ignore_errors=True)
    os.makedirs(part)
    with tarfile.open(tarball) as t:
        for m in t:
            top, _, rest = m.name.partition("/")
            if top != name:
                raise SystemExit(f"{tarball}: {m.name} is not under {name}")
            if not rest:
                continue
            dest = os.path.normpath(os.path.join(part, rest))
            if not dest.startswith(part + os.sep):
                raise SystemExit(f"{tarball}: {m.name} leaves the tree")
            if m.isdir():
                os.makedirs(dest, exist_ok=True)
                continue
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            if m.isfile():
                with t.extractfile(m) as src, open(dest, "wb") as f:
                    shutil.copyfileobj(src, f)
                os.chmod(dest, 0o755 if m.mode & 0o111 else 0o644)
            elif links and m.issym() and _inside(part, dest, m.linkname):
                os.symlink(m.linkname, dest)
            else:
                raise SystemExit(f"{tarball}: {m.name} is not a file, a directory or a link inside {name}")
    os.rename(part, root)
    return root


def source(out, cache):
    """The OpenJDK source tree of the pinned release, fetched and unpacked as needed."""
    os.makedirs(cache, exist_ok=True)
    tarball = fetch(cache, pins.SRC_TARBALL, pins.SRC_URL, pins.SRC_SHA256)
    return unpack(tarball, out, pins.SRC_NAME)


def boot_jdk(out, cache):
    """The home of the pinned boot JDK, fetched and unpacked as needed."""
    os.makedirs(cache, exist_ok=True)
    tarball = fetch(cache, pins.BOOT_TARBALL, pins.BOOT_URL, pins.BOOT_SHA256)
    return unpack(tarball, out, pins.BOOT_NAME, links=True)


def libffi(out, cache):
    """The pinned libffi source tree, fetched and unpacked as needed."""
    os.makedirs(cache, exist_ok=True)
    tarball = fetch(cache, pins.LIBFFI_TARBALL, pins.LIBFFI_URL, pins.LIBFFI_SHA256)
    return unpack(tarball, out, pins.LIBFFI_NAME)
