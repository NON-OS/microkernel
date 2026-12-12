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
"""Fetch the pinned compiler zip into a cache, refused unless its sha256 is
the pinned one, and unpack it under OUT once: every member a file or a
directory under the one top directory of the zip, none outside it, and a
file marked executable kept executable (the scripts of bin/)."""

import os
import shutil
import stat
import zipfile

from nonos_rust_musl.tree import fetch

from . import pins


def _member(part, top, info, archive):
    """The path under `part` that `info` unpacks to; refused when it is not
    a file or a directory under `top`."""
    name = info.filename
    head, _, rest = name.partition("/")
    if head != top:
        raise SystemExit(f"{archive}: {name} is not under {top}")
    kind = stat.S_IFMT(info.external_attr >> 16)
    if kind not in (0, stat.S_IFREG, stat.S_IFDIR):
        raise SystemExit(f"{archive}: {name} is not a file or a directory")
    dest = os.path.normpath(os.path.join(part, rest)) if rest else part
    if dest != part and not dest.startswith(part + os.sep):
        raise SystemExit(f"{archive}: {name} leaves the tree")
    return dest


def unpack(archive, out, top, name):
    """OUT/NAME from the members of `archive` under `top`. Returns OUT/NAME."""
    root = os.path.join(out, name)
    if os.path.isdir(root):
        return root
    part = root + ".part"
    shutil.rmtree(part, ignore_errors=True)
    os.makedirs(part)
    with zipfile.ZipFile(archive) as z:
        for info in z.infolist():
            dest = _member(part, top, info, archive)
            if info.is_dir():
                os.makedirs(dest, exist_ok=True)
                continue
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            with z.open(info) as src, open(dest, "wb") as f:
                shutil.copyfileobj(src, f)
            os.chmod(dest, 0o755 if (info.external_attr >> 16) & 0o111 else 0o644)
    os.rename(part, root)
    return root


def compiler(out, cache):
    """The home of the pinned Kotlin compiler, fetched and unpacked as needed."""
    os.makedirs(cache, exist_ok=True)
    archive = fetch(cache, pins.ZIP, pins.URL, pins.SHA256)
    return unpack(archive, out, pins.TOP, pins.NAME)
