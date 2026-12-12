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
"""The proc-macro decision of userland/nonos_rustc, held on the build
machine before anything is built.

A proc-macro is a crate rustc loads into itself as a shared object while it
compiles the crates that use it. NONOS has no dynamic loader, and the NONOS
user target sets no dynamic linking, so rustc refuses the crate type there
(`dropping unsupported crate type proc-macro`) and a rustc that runs on NONOS
can load none. The route taken is a build graph with no proc-macro: ripgrep
with its default features, where serde_derive is a dev-dependency alone and
the dependency of serde_core on it is under cfg(any()), never compiled. A
graph that holds one is refused here; nothing is built for it."""

import json
import os
import subprocess

from . import pins

# The dependency kinds a build of the program takes: normal and build. A
# dev-dependency is built by `cargo test` alone.
BUILT = (None, "build")


def reachable(meta):
    """The ids of the packages reachable from the root of `meta` (the
    output of cargo metadata --filter-platform) through normal and build
    dependencies, the root among them."""
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    seen, todo = set(), [meta["resolve"]["root"]]
    while todo:
        pid = todo.pop()
        if pid in seen:
            continue
        seen.add(pid)
        for dep in nodes[pid]["deps"]:
            if any(k["kind"] in BUILT for k in dep["dep_kinds"]):
                todo.append(dep["pkg"])
    return seen


def proc_macros(meta):
    """The names of the proc-macro packages of reachable(meta), sorted."""
    packages = {p["id"]: p for p in meta["packages"]}
    return sorted(packages[p]["name"] for p in reachable(meta)
                  if any("proc-macro" in t["kind"] for t in packages[p]["targets"]))


def metadata(crate, target):
    """cargo metadata of `crate` for `target`, offline, from its lock, by
    the cargo of the pinned nightly wherever `crate` is."""
    out = subprocess.run(["cargo", "metadata", "--offline", "--locked", "--format-version", "1",
                          "--filter-platform", str(target)], cwd=crate, env=pins.toolchain_env(os.environ),
                         capture_output=True, text=True)
    if out.returncode:
        raise SystemExit(f"cargo metadata in {crate}: {out.stderr.strip()[-2000:]}")
    return json.loads(out.stdout)


def refuse(meta):
    """Exit with the names when the graph of `meta` holds a proc-macro;
    else the count of packages the build takes."""
    found = proc_macros(meta)
    if found:
        raise SystemExit("a proc-macro in the build graph, which rustc on NONOS cannot load: "
                         + ", ".join(found))
    return len(reachable(meta))
