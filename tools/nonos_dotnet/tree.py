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
"""The tree of an unpacked package. unpack makes each file of the package
new under OUT (no mode of the package is kept) and refuses a link or a name
that leaves OUT. digest gives the files as one text, a line per entry under
OUT sorted by name, with the sha256 and mode of each file, so that a kept
OUT is held to the bytes it was unpacked to; a link or any entry that is
neither file nor directory is named by its kind, and unpack makes none."""

import hashlib
import os
import shutil
import stat
import zipfile


def entry(path, rel):
    st = os.lstat(path)
    if stat.S_ISDIR(st.st_mode):
        return f"dir {rel}\n"
    if not stat.S_ISREG(st.st_mode):
        return f"other {rel}\n"
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while chunk := f.read(1 << 20):
            h.update(chunk)
    return f"file {h.hexdigest()} {stat.S_IMODE(st.st_mode):o} {rel}\n"


def digest(out):
    """The text of the tree OUT; the same text for the same bytes only."""
    lines = []
    for top, dirs, files in os.walk(out):
        for name in dirs + files:
            path = os.path.join(top, name)
            lines.append(entry(path, os.path.relpath(path, out)))
    return "".join(sorted(lines))


def unpack(path, out):
    """Each file of the package under OUT; a link or a name that leaves OUT
    is refused. held.package makes a file executable, by name."""
    root = os.path.realpath(out)
    os.makedirs(root, exist_ok=True)
    with zipfile.ZipFile(path) as z:
        for info in z.infolist():
            dest = os.path.realpath(os.path.join(root, info.filename))
            if not dest.startswith(root + os.sep):
                raise ValueError(f"{info.filename}: outside the package")
            if stat.S_ISLNK(info.external_attr >> 16):
                raise ValueError(f"{info.filename}: a link in the package")
            if info.is_dir():
                os.makedirs(dest, exist_ok=True)
                continue
            os.makedirs(os.path.dirname(dest), exist_ok=True)
            with z.open(info) as src, open(dest, "xb") as f:
                shutil.copyfileobj(src, f)
