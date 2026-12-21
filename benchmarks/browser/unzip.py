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
"""Unpack a zip as its maker meant it: each member with the Unix mode bits
the archive records, which `python3 -m zipfile` drops, so a browser's
helper programs stay executable. A member whose path would land outside
the target directory, absolute or through `..`, is refused before any byte
is written.

    python3 -I unzip.py ARCHIVE DIR"""

import os
import stat
import sys
import zipfile


def extract(archive, dest):
    """Unpack `archive` into `dest`; the number of members written."""
    root = os.path.realpath(dest)
    with zipfile.ZipFile(archive) as z:
        members = z.infolist()
        for m in members:
            target = os.path.realpath(os.path.join(root, m.filename))
            if target != root and not target.startswith(root + os.sep):
                raise ValueError(f"{m.filename} would land outside {dest}")
        for m in members:
            path = z.extract(m, root)
            mode = (m.external_attr >> 16) & 0o7777
            if mode and not m.is_dir():
                os.chmod(path, stat.S_IMODE(mode))
    return len(members)


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("usage: unzip.py ARCHIVE DIR")
    print(f"unzip: {extract(sys.argv[1], sys.argv[2])} members")
