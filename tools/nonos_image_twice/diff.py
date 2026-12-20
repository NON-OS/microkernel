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
"""Name what differs inside two copies of one FAT partition: each file whose
contents, size, attributes or timestamps differ, each file in one copy alone,
and, when every file matches, that the difference lies in the volume itself
(boot sector, FAT or free space).

A region that differs only says where to look; a reproducibility fix needs the
file and the field, so the cause can be found where the file is made."""

from . import fat

FIELDS = ("contents", "size", "attributes", "created", "written", "accessed")


def lines(a, b):
    """The differences between two volumes, one line each; [] when the two
    volumes are the same bytes."""
    if a == b:
        return []
    try:
        fa, fb = fat.files(a), fat.files(b)
    except fat.FatError as e:
        return [f"not a FAT volume both builds can read: {e}"]
    out = []
    for path in sorted(set(fa) | set(fb)):
        if path not in fb or path not in fa:
            out.append(f"{path}: only in the {'first' if path in fa else 'second'} build")
            continue
        changed = [f for f, x, y in zip(FIELDS, fa[path], fb[path]) if x != y]
        if changed:
            out.append(f"{path}: {', '.join(changed)}")
    return out or ["every file matches: the boot sector, a FAT or free space differs"]


def partition(path_a, path_b, first, end):
    """lines() over the bytes [first, end) of two images."""
    def cut(p):
        with open(p, "rb") as f:
            f.seek(first)
            return f.read(end - first)
    return lines(cut(path_a), cut(path_b))
