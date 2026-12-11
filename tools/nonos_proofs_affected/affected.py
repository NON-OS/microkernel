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
"""The proof crates a unit reaches: those whose inputs (inputs.py) hold a
file the unit changed, or lie under a directory it changed a file in."""

import subprocess
from pathlib import Path

from . import discover, inputs


def changed(root, base):
    """Files that differ between `base` and HEAD, as absolute paths."""
    out = subprocess.run(["git", "-C", str(root), "diff", "--name-only", f"{base}...HEAD"],
                         check=True, capture_output=True, text=True).stdout
    return [(root / line).resolve() for line in out.splitlines() if line]


def reached(root, paths):
    """Each proof crate whose inputs hold one of `paths`."""
    out = []
    for crate in discover.crates(root):
        dirs, files = inputs.inputs(crate, root)
        if any(p in files or any(p.is_relative_to(d) for d in dirs) for p in paths):
            out.append(crate)
    return out
