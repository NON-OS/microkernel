#!/usr/bin/env python3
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

"""Every Cargo.lock holds the path dependencies of its crate, before an image build.

The image builds each crate with --locked, so a Cargo.toml that gains a path
dependency without its Cargo.lock following fails `make dev-image` late. For
every committed Cargo.lock, this follows the path dependencies of the crate (its
own dev-dependencies and optional dependencies included, theirs not: cargo
locks the optional dependency of another crate only when a feature turns it on,
which this does not resolve) through their Cargo.toml files, and refuses:
- a crate reached that the lock has no package for;
- a lock package that lacks a path dependency of its crate among its
  dependencies.
It reads files only: no cargo, no network.

Usage: check_path_locks.py [ROOT], ROOT defaulting to the checkout.
"""
import pathlib
import subprocess
import sys
import tomllib

KINDS = ("dependencies", "build-dependencies", "dev-dependencies")


def path_deps(manifest: pathlib.Path, own_dev: bool) -> list:
    """(package name, its directory) for each path dependency of `manifest`."""
    t = tomllib.loads(manifest.read_text())
    ws = t.get("workspace", {}).get("dependencies", {})
    tables = [t] + list(t.get("target", {}).values())
    out = []
    for table in tables:
        for kind in KINDS:
            if kind == "dev-dependencies" and not own_dev:
                continue
            for key, spec in table.get(kind, {}).items():
                if isinstance(spec, dict) and spec.get("workspace"):
                    spec = ws.get(key, spec)
                if not isinstance(spec, dict) or "path" not in spec:
                    continue
                if spec.get("optional") and not own_dev:
                    continue
                d = (manifest.parent / spec["path"]).resolve()
                name = tomllib.loads((d / "Cargo.toml").read_text())["package"]["name"]
                out.append((name, d))
    return out


def lock_packages(lock: pathlib.Path) -> dict:
    """Package name to the names its lock entry depends on, for the packages
    of this tree only: a path package has no `source`. A registry or git
    package of the same name (a crate a git dependency vendors under the
    name of one here) is another package and never stands in for it."""
    pkgs = {}
    for p in tomllib.loads(lock.read_text()).get("package", []):
        if "source" not in p:
            pkgs[p["name"]] = {d.split(" ")[0] for d in p.get("dependencies", [])}
    return pkgs


def check(lock: pathlib.Path) -> list:
    root = lock.parent / "Cargo.toml"
    if not root.exists() or "package" not in tomllib.loads(root.read_text()):
        return []
    pkgs, bad = lock_packages(lock), []
    seen, todo = set(), [(root, True)]
    while todo:
        manifest, own_dev = todo.pop()
        name = tomllib.loads(manifest.read_text())["package"]["name"]
        if name in seen:
            continue
        seen.add(name)
        if name not in pkgs:
            bad.append(f"{lock}: no package {name}")
            continue
        for dep, d in path_deps(manifest, own_dev):
            if dep not in pkgs[name]:
                bad.append(f"{lock}: {name} does not list its path dependency {dep}")
            todo.append((d / "Cargo.toml", False))
    return bad


def main() -> int:
    root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
    files = subprocess.run(["git", "ls-files", "*Cargo.lock"], cwd=root, capture_output=True,
                           text=True, check=True).stdout.split()
    bad = []
    for f in files:
        bad += check(root / f)
    for line in bad:
        print(line)
    if bad:
        return 1
    print(f"path locks: {len(files)} committed Cargo.lock files hold their path dependencies")
    return 0


if __name__ == "__main__":
    sys.exit(main())
