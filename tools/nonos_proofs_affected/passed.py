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
"""A crate that passed is not run again while nothing it reads has changed.

A landing that main overtakes tests its crates again on the new main, most
often for files they never read. The key of a pass covers every tracked file
tools/nix/inputs.json names for the crate or inputs.py finds, by its git
blob, the signed files that stand in the tree, the manifests cargo looks for
on the way up, this tool, the compiler, and the NONOS_, CARGO and RUST
variables. inputs.json is
what the nix sandbox gives the same tests, so a file missing from it fails
there, and tools/nonos-unit-check fails a stale one in the same landing."""

import hashlib
import json
import os
import platform
import subprocess
import time

from .discover import as_lane
from .inputs import tested

LASTS = 24 * 3600
TOOL = "tools/nonos_proofs_affected/"
VARS = ("NONOS_", "CARGO", "RUST")


def _git(root, *args):
    return subprocess.run(["git", "-C", str(root), *args], check=True,
                          capture_output=True, text=True).stdout


def under(p, d):
    return d == "." or p == d or p.startswith(d + "/")


def reads(entry, path):
    """Whether tools/nix/src.nix gives the build `path`, markdown too."""
    if any(under(path, m) for m in entry["md"]):
        return True
    return any(under(path, i) for i in entry["include"]) \
        and not any(under(path, x) for x in entry["exclude"])


def above(name):
    """The manifests cargo looks for over a crate, for a workspace."""
    parts = name.split("/")
    return {"/".join([*parts[:n], "Cargo.toml"]) for n in range(len(parts))}


def over(path):
    """A path and each directory over it."""
    parts = path.split("/")
    return ["/".join(parts[:n]) for n in range(1, len(parts) + 1)]


class Passes:
    def __init__(self, root, store, env, never=()):
        self.root, self.store, self.never = root, store, set(never)
        self.table = json.loads((root / "tools/nix/inputs.json").read_text())
        self.head = _git(root, "rev-parse", "HEAD")
        self.clean = self.unchanged()
        self.blobs = {}
        for line in _git(root, "ls-tree", "-r", "HEAD").splitlines():
            meta, path = line.split("\t", 1)
            self.blobs[path] = meta
        self.host = [platform.machine(), self._rustc()]
        self.host += [f"{k}={v}" for k, v in sorted(env.items())
                      if k.startswith(VARS) and "KEY" not in k]

    def unchanged(self):
        """Whether the tree is still the commit the blobs are of: a change that
        is not committed has no blob to go by."""
        return _git(self.root, "rev-parse", "HEAD") == self.head \
            and not _git(self.root, "status", "--porcelain").strip()

    def _rustc(self):
        return subprocess.run(["rustc", "-vV"], cwd=self.root, check=True,
                              capture_output=True, text=True).stdout

    def key(self, crate):
        """What a pass of the lane rests on, or None when it always runs: its
        crate's inputs, and its name and arguments, so a lane of the same
        crate with a feature passes apart."""
        lane = as_lane(crate, self.root)
        crate = lane.dir
        name = crate.relative_to(self.root).as_posix()
        entry = self.table.get(name)
        if entry is None or crate in self.never or not self.clean:
            return None
        up = above(name)
        dirs, files = tested(crate, self.root)
        found = {p.relative_to(self.root).as_posix() for p in dirs | files}
        lines = self.host + [name, lane.name, " ".join(lane.args)] + [
            f"{meta} {path}" for path, meta in self.blobs.items()
            if path.startswith(TOOL) or path in up or reads(entry, path)
            or not found.isdisjoint(over(path))]
        for path in entry["signed"]:
            f = self.root / path
            if f.is_file():
                lines.append(f"{path} {hashlib.sha256(f.read_bytes()).hexdigest()}")
            elif f.exists():
                return None
        return hashlib.sha256("\n".join(lines).encode()).hexdigest()

    def held(self, key):
        """When the same key last passed, if within a day."""
        try:
            at = os.stat(self.store / key).st_mtime
        except OSError:
            return None
        return at if 0 <= time.time() - at < LASTS else None

    def keep(self, key):
        if not self.unchanged():
            return
        self.store.mkdir(parents=True, exist_ok=True)
        for f in self.store.iterdir():
            if time.time() - f.stat().st_mtime >= LASTS:
                f.unlink(missing_ok=True)
        (self.store / key).touch()
