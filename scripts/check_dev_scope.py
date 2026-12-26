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
"""The dev-scope flake check (tools/nix/dev-scope.nix, adr/0007-dev-set-scoped-tests.md).

  check_dev_scope.py DATA IMAGE_DRV SET_DRV   what the flake evaluated, and two derivation files
  check_dev_scope.py --self-test              altered data, each refused (dev_scope_selftest.py)

The carried list of each output that is not a release and of each synthetic
case is the dev_only slugs a feature enables or a group store_groups.packed
chooses names; no dev_only row shares its dir; store.json is in normal form
and names no file under the target directory of a dev_only row but its ELF,
which storeNames and the seal (dev_scope.owns) would read apart;
no release output has devCapsules; the release kernel guard fails standard
with each of ADDED and passes it alone; and the derivation closure of
selftest-dev holds no capsule its list leaves out."""

import json
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_preflight import store_groups  # noqa: E402

ADDED = ["nonos-capsule-tide", "nonos-capsule-spawn-proof", "nonos-capsule-city", "nonos-capsule-records",
         "nonos-capsule-linux-box"]
CAPSULE = re.compile(r"/nix/store/[a-z0-9]{32}-nonos-capsule-([^/\s]+)\.drv")
DRV = re.compile(r'/nix/store/[a-z0-9]{32}-[^"\s/]+\.drv')


def names(e, path):
    """The keys storeNames of tools/nix/image.nix matches a store file by."""
    elf = f"{e['dir']}/target/{e['target']}/release/{e['bin']}"
    return path in (elf, e["cert"], e["manifest"], e["trailer"]) or path.startswith(f"target/upstream-{e['slug']}/")


def expected(case, rows, groups):
    files = [x["file"] for g in store_groups.packed(case, set(case["enabled"])) for x in groups[g]]
    return {e["slug"] for e in rows if e["dev_only"]
            and (e["feature"] in case["enabled"] or any(names(e, f) for f in files))}


def failures(data, graphs, rows, groups):
    out = []
    for case in data["outputs"] + data["synthetic"]:
        want, got = expected(case, rows, groups), set(case["list"])
        if case["release"] or want != got:
            out.append(f"{case['name']}: carries {sorted(got - want)} beyond and leaves out {sorted(want - got)}")
    dev = [e for e in rows if e["dev_only"]]
    out += [f"{e['slug']} shares its dir {e['dir']}" for e in dev if sum(r["dir"] == e["dir"] for r in rows) > 1]
    files = [x["file"] for g in groups.values() for x in g]
    out += [f"store.json: {f} is not in normal form" for f in files
            if os.path.normpath(f) != f or f == ".." or f.startswith(("/", "../"))]
    out += [f"store.json: {f} is under the target directory of {e['slug']} and not its ELF, which storeNames "
            "does not match and the seal does (dev_scope.owns)" for f in files for e in dev
            if f.startswith(f"{e['dir']}/target/") and not names(e, f)]
    out += [f"release output {r['name']} has devCapsules" for r in data["releases"] if r["devCapsules"]]
    guard = data["guard"]
    if not (guard["standard"]["embedded"] and guard["standard"]["ready"]):
        out.append("standard alone fails the release kernel guard")
    if sorted(g["feature"] for g in guard["added"]) != sorted(ADDED):
        out.append(f"the guard cases are not {ADDED}")
    out += [f"standard with {g['feature']} passes the release kernel guard" for g in guard["added"]
            if g["embedded"] or g["ready"]]
    away = {e["slug"] for e in dev} - set(data["closure"])
    out += [f"selftest-dev builds nonos-capsule-{name}, which it does not carry" for name in
            sorted({n for graph in graphs for n in CAPSULE.findall(graph)}) if {name, name.removesuffix("-dev")} & away]
    return out


def walk(drv):
    """Every derivation file in the closure of `drv`, read from the files
    themselves: the closure of the input sources of the check holds them all."""
    seen, todo = set(), [drv]
    while todo:
        path = todo.pop()
        if path not in seen:
            seen.add(path)
            todo += DRV.findall(Path(path).read_text(errors="replace"))
    return "\n".join(sorted(seen))


def main(argv):
    rows = json.loads((ROOT / "tools/nix/capsules.json").read_text())
    groups = json.loads((ROOT / "tools/nix/store.json").read_text())
    if argv == ["--self-test"]:
        from dev_scope_selftest import self_test

        return self_test(rows, groups, sys.modules[__name__])
    if len(argv) != 3:
        sys.exit(__doc__)
    data = json.loads(Path(argv[0]).read_text())
    found = failures(data, [walk(p) for p in argv[1:]], rows, groups)
    print("".join(f"dev-scope: {f}\n" for f in found), end="")
    print(f"dev-scope: {len(data['outputs'])} outputs and {len(data['synthetic'])} synthetic cases, "
          f"{len(found)} problems")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
