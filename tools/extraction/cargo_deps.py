# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The path dependencies of a crate, from its Cargo.toml (mount_walk.py)."""

import tomllib


def path_deps(crate_dir, root):
    """The crates under ROOT CRATE_DIR builds as path dependencies, with
    theirs: any table named *dependencies, at the top or under a target; and
    whether it builds no other dependency, one whose macros it cannot read."""
    found, todo, sealed = [], [crate_dir], True
    while todo:
        manifest = todo.pop() / "Cargo.toml"
        if not manifest.is_file():
            continue
        doc = tomllib.loads(manifest.read_text())
        # A build script may write code a reader of the tree never sees.
        build = doc.get("package", {}).get("build", (manifest.parent / "build.rs").is_file())
        sealed = sealed and build is False
        tables = [doc] + list(doc.get("target", {}).values())
        for spec in (v for t in tables for k, d in t.items() if k.endswith("dependencies") for v in d.values()):
            dep = isinstance(spec, dict) and "path" in spec and (manifest.parent / spec["path"]).resolve()
            sealed = sealed and bool(dep) and dep.is_relative_to(root.resolve())
            if dep and dep.is_relative_to(root.resolve()) and dep not in found:
                found.append(dep)
                todo.append(dep)
    return found, sealed
