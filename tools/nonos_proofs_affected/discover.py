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
"""Every test lane of the tree: each proof crate, found by the name of its
directory, so a new one is never left out of a list, and each crate
tools/nix/test-lanes.json names, as tools/nix/checks.nix runs them, a key
<dir>+<feature> the crate again with the arguments the file gives it."""

import json
from pathlib import Path
from typing import NamedTuple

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


class Lane(NamedTuple):
    """One run of cargo test: its name as the flake's lanes have it, the crate
    it runs in and what it adds to cargo test."""
    name: str
    dir: Path
    args: tuple


def as_lane(x, root):
    """A lane, or a crate directory as the lane of that crate alone."""
    if isinstance(x, Lane):
        return x
    return Lane(x.relative_to(root).as_posix(), x, ())


def lanes(root):
    """Each proof crate and each key of tools/nix/test-lanes.json, once; a
    tree without the file has the proof crates alone."""
    lanes_file = root / "tools/nix/test-lanes.json"
    table = json.loads(lanes_file.read_text()) if lanes_file.exists() else {}
    out = {}
    for d in crates(root):
        out[d.relative_to(root).as_posix()] = as_lane(d, root)
    # A key of the file, a proof crate among them, runs with its arguments.
    for key, args in table.items():
        out[key] = Lane(key, root / key.split("+", 1)[0], tuple(args.split()))
    return sorted(out.values())
