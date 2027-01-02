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
"""The profiles as config.nix resolves them (tools/nix/profiles.json), and
writing that file again with nix: the nixpkgs of the flake lib when the
the inputs of the flake can be reached, else <nixpkgs/lib>."""

import json
import subprocess
from pathlib import Path

PROFILES = "tools/nix/profiles.json"
EXPR = "import {root}/tools/nix/profiles.nix {{ root = {root}; lib = {lib}; }}"
# A flake whose inputs cannot be reached waits on the network; the next lib
# is tried after this many seconds.
TIMEOUT = 90
# Through git, which gives nix the files it knows. With path: each run copies
# every file of the folder, build folders and all. A clone may be shallow.
FLAKE = '(builtins.getFlake "git+file://{root}?shallow=1")'
LIBS = (FLAKE + ".inputs.nixpkgs.lib", "import <nixpkgs/lib>")
NIX = ("nix", "--extra-experimental-features", "nix-command flakes", "eval", "--impure", "--json", "--expr")


def load(root):
    with open(Path(root) / PROFILES) as f:
        return json.load(f)


def generate(root):
    """profiles.json content from config.nix, or raise RuntimeError."""
    root = str(Path(root).resolve())
    last = ""
    for lib in LIBS:
        expr = EXPR.format(root=root, lib=lib.format(root=root))
        try:
            r = subprocess.run([*NIX, expr], capture_output=True, text=True, timeout=TIMEOUT)
        except subprocess.TimeoutExpired:
            last = [f"{lib.split('.')[0]}: no answer in {TIMEOUT} s"]
            continue
        if r.returncode == 0:
            return json.dumps(json.loads(r.stdout), indent=1, sort_keys=True) + "\n"
        last = r.stderr.strip().splitlines()[-1:] or [""]
    raise RuntimeError(f"nix eval failed: {last[0]}")


def images(profiles):
    """(label, resolved) for every image: `<profile>` and `<profile>-dev`."""
    for name in sorted(profiles):
        yield name, profiles[name]["image"]
        if name != "dev":
            yield f"{name}-dev", profiles[name]["dev"]
