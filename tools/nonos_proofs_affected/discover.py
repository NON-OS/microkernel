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
"""Every proof crate in the tree, found by the name of its directory, so a new
one is never left out of a list."""

from pathlib import Path

SKIP = {"target", "fuzz", "third_party", ".git", "node_modules"}


def crates(root):
    """Each directory under `root` named `*_proofs` that holds a Cargo.toml."""
    found = []
    for toml in root.rglob("Cargo.toml"):
        d = toml.parent
        rel = d.relative_to(root)
        if any(p in SKIP or p.startswith(".") for p in rel.parts):
            continue
        if d.name.endswith("_proofs"):
            found.append(d)
    return sorted(found)
