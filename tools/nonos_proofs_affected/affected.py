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
"""The test lanes a unit reaches: those whose crate rests on a file the unit
changed (inputs.tested: what it compiles, and what its tests read at run
time), or on a directory the unit changed a file in that its tests can read
(given.py)."""

import subprocess
from pathlib import Path

from . import discover, given, inputs


def changed(root, base):
    """Files that differ between `base` and HEAD, as absolute paths."""
    out = subprocess.run(["git", "-C", str(root), "diff", "--no-renames", "--name-only", f"{base}...HEAD"],
                         check=True, capture_output=True, text=True).stdout
    return [(root / line).resolve() for line in out.splitlines() if line]


def names(root, paths):
    return {p.relative_to(root).as_posix() for p in paths}


def reached(root, paths):
    """Each test lane (discover.lanes) whose crate's inputs hold one of
    `paths`. A directory holds a path when it is that path or one above it,
    so one set of those answers for every crate no path is near."""
    paths, table = set(paths), given.table(root)
    above = paths.union(*(p.parents for p in paths))
    out = []
    for lane in discover.lanes(root):
        dirs, files = inputs.tested(lane.dir, root)
        if paths.isdisjoint(files) and above.isdisjoint(dirs):
            continue
        entry = table.get(lane.dir.relative_to(root).as_posix())
        dirs, files = names(root, dirs), names(root, files)
        if any(given.reads(entry, p, dirs, files) for p in names(root, paths)):
            out.append(lane)
    return out
