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
"""The check: over the sdk tree at the pinned commit, every DEPS entry the
runtime build reads (reads.py) whose condition holds on the build host
(deps.holds) is pinned, a git entry by the same repository and commit, a
cipd entry by what takes its place; and every pin is such an entry, so no
pin is stale or of a repository the build does not read."""

from . import deps, pins as pinlib, reads


def problems(pins, deps_text, tree):
    """What the pins leave out or hold beyond the build, for the sdk TREE
    whose DEPS file reads DEPS_TEXT; an empty list when nothing."""
    env, entries = deps.load(deps_text)
    reached = reads.read_entries(tree, entries, reads.named(tree))
    read = {e["path"]: e for e in entries if e["path"] in reached and deps.holds(e["condition"], env)}
    pinned, replaced = pinlib.by_path(pins), pins["replaced"]
    bad = []
    for path, e in sorted(read.items()):
        why = ", ".join(reached[path][:3])
        if e["type"] == "git":
            pin = pinned.get(path)
            if pin is None:
                bad.append(f"{path}: read by the build ({why}) and not pinned")
            elif (pin["url"], pin["commit"]) != (e["url"], e["rev"]):
                bad.append(f"{path}: pinned at {pin['url']}@{pin['commit']}, DEPS has {e['url']}@{e['rev']}")
        elif path not in replaced:
            bad.append(f"{path}: a cipd entry read by the build ({why}) with nothing in its place")
    for path in sorted(set(pinned) - set(read) - {"."}):
        bad.append(f"{path}: pinned and not a git entry of DEPS the build reads")
    for path in sorted(set(replaced) - {p for p, e in read.items() if e["type"] == "cipd"}):
        bad.append(f"replaced {path}: not a cipd entry of DEPS the build reads")
    return bad


def check_tree(pins, tree, nar_hash):
    """problems() over TREE, which must be the tree of the sdk pin."""
    sdk = pinlib.by_path(pins)["."]
    got = nar_hash(tree)
    if got != sdk["hash"]:
        return [f"{tree}: tree hash {got}, the sdk pin is {sdk['hash']}"]
    with open(f"{tree}/DEPS", encoding="utf-8") as f:
        return problems(pins, f.read(), tree)
