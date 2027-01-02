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
"""Which files below the directories of a lane its tests can read.

inputs.py counts a directory whole, and with it the pages of a crate and the
crates nested in it, such as its fuzz/. tools/nix/src.nix runs the same tests
without either, by the table of tools/nix/inputs.json: a page is there only
when a source names it, and a nested crate only when one is used. So a change
to one of them reaches no test, and two lanes that make proofs took half the
run for a page of a fuzz crate."""

import json


def table(root):
    """tools/nix/inputs.json, or nothing where a tree has none."""
    f = root / "tools/nix/inputs.json"
    return json.loads(f.read_text()) if f.is_file() else {}


def under(p, d):
    return d == "." or p == d or p.startswith(d + "/")


def over(path):
    """A path and each directory over it."""
    parts = path.split("/")
    return ["/".join(parts[:n]) for n in range(1, len(parts) + 1)]


def reads(entry, path, dirs, files):
    """Whether the tests of a lane can read `path`, where its sources name
    `dirs` and `files` (inputs.tested) and `entry` is its line of the table.
    All are names from the root. A lane with no line reads all of a directory."""
    if path in files or path in dirs:
        return True
    above = [d for d in over(path) if d in dirs]
    if entry is None or not above:
        return bool(above)
    if any(under(path, m) for m in entry["md"]):
        return True
    nested = [x for x in entry["exclude"] if under(path, x)]
    return not path.endswith(".md") and any(all(under(d, x) for x in nested) for d in above)
