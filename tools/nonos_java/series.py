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
"""The patch series of userland/nonos_java as files: each patch in the
order build.sh applies it, the per-file diffs of a patch, and the lines a
diff adds. Read by apply.py and by the tests, with no OpenJDK source."""

import os
import re

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PATCHES = os.path.join(ROOT, "userland", "nonos_java", "patches")


def series(directory=PATCHES):
    """(name, text) of each patch, in the order build.sh applies them."""
    out = []
    for name in sorted(n for n in os.listdir(directory) if n.endswith(".patch")):
        with open(os.path.join(directory, name), encoding="utf-8") as f:
            out.append((name, f.read()))
    return out


def parts(text):
    """The per-file diffs of one patch: (path, diff, added)."""
    out = []
    for d in re.split(r"(?m)^(?=--- (?:a/|/dev/null))", text)[1:]:
        old, new = re.match(r"--- (\S+)\n\+\+\+ b/(\S+)\n", d).groups()
        out.append((new, d, old == "/dev/null"))
    return out


def changed(directory=PATCHES):
    """The paths the series changes that the source already has, sorted."""
    return sorted({path for _, text in series(directory) for path, _, added in parts(text) if not added})


def added_lines(diff):
    return [line[1:] for line in diff.splitlines() if line.startswith("+") and not line.startswith("+++")]
