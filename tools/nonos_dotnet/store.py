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
"""The Nix store paths of the pins: each realised from the binary cache
(nix-store -r, which takes only a signed path) and then held to the NAR
hash of the pin, hashed again from the files as they are, before any of it
runs. verify evaluates each attribute over the nixpkgs of flake.lock and
needs the store path of the pin."""

import json
import os
import subprocess

from . import pins as pinlib

NIX = ("nix", "--extra-experimental-features", "nix-command")


def run(*cmd):
    return subprocess.run(cmd, check=True, capture_output=True, text=True).stdout.strip()


def nar_hash(path):
    return run(*NIX, "hash", "path", "--type", "sha256", "--sri", path)


def problems(name, pin, hasher=nar_hash):
    """What keeps the store path of PIN from being the one pinned."""
    if not os.path.isdir(pin["path"]):
        return [f"store {name}: {pin['path']} is not in the store"]
    got = hasher(pin["path"])
    if got != pin["nar_hash"]:
        return [f"store {name}: NAR hash {got}, pinned {pin['nar_hash']}"]
    return []


def held(pins, realise=True, hasher=nar_hash):
    """Each store path realised and held; (paths by name, problems)."""
    bad, paths = [], {}
    for name, pin in sorted(pins["store"].items()):
        if realise and not os.path.isdir(pin["path"]):
            try:
                run("nix-store", "-r", pin["path"])
            except (OSError, subprocess.CalledProcessError) as e:
                bad.append(f"store {name}: not realised: {e}")
                continue
        found = problems(name, pin, hasher)
        bad += found
        if not found:
            paths[name] = pin["path"]
    return paths, bad


def nixpkgs(lock=os.path.join(pinlib.TOP, "flake.lock")):
    with open(lock, encoding="utf-8") as f:
        return json.load(f)["nodes"]["nixpkgs"]["locked"]


def evaluated(attr, locked):
    """The out path of ATTR over the nixpkgs LOCKED names, for x86_64-linux:
    the tree of its NAR hash where the store holds it, else fetched."""
    tree = run("nix-store", "--print-fixed-path", "--recursive", "sha256", locked["narHash"], "source")
    src = f"builtins.storePath {tree}" if os.path.isdir(tree) else \
        f"builtins.fetchTree (builtins.fromJSON ''{json.dumps(locked)}'')"
    expr = f'(import ({src}) {{ system = "x86_64-linux"; }}).{attr}.outPath'
    return run(*NIX, "eval", "--raw", "--impure", "--expr", expr)


def verify(pins, evaluate=evaluated):
    """Each attribute evaluated over flake.lock: the store path of the pin."""
    bad, locked = [], nixpkgs()
    for name, pin in sorted(pins["store"].items()):
        got = evaluate(pin["attr"], locked)
        print(f"store {name} {pin['attr']} {got}")
        if got != pin["path"]:
            bad.append(f"store {name}: {pin['attr']} is {got} over flake.lock, pinned {pin['path']}")
    return bad
