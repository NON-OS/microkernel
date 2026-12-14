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
"""Hold every tool program to the file service alone in its signed manifest.

The kernel refuses a manifest of a tool namespace unless its signed peer
list is vfs_pool alone (src/security/local_build/tool_peers.rs). This reads
the namespaces of TOOL_TREES (src/security/local_build/tool_trees.rs) and
fails when a Capsule.mk of one of them sets any CAPSULE_IPC_PEERS other than
`vfs_pool`, sets none, or when no Capsule.mk carries a namespace the table
names, but one of UNBUILT, a tree whose capsule is not built yet, which no
Capsule.mk may carry while it is listed there. --self-test plants a
Capsule.mk with no list, and the other shapes.
"""

import argparse
import re
import sys
import tempfile
from pathlib import Path

TREES = "src/security/local_build/tool_trees.rs"
WANT = "vfs_pool"
# A tree with no capsule yet; go-test has its capsule since G3 of
# adr/0006-clang-lld-image-bound-go-run.md.
UNBUILT = set()


def namespaces(text):
    return re.findall(r'^\s*namespace:\s*"([^"]+)",', text, re.M)


def mk_value(key, text):
    m = re.search(rf"^{key}\s*:=[ \t]*(.*?)[ \t]*$", text, re.M)
    return m.group(1) if m else None


def problems(root, unbuilt=UNBUILT):
    tools = namespaces((root / TREES).read_text())
    if not tools:
        return [f"{TREES}: names no tool namespace"]
    out, seen = [], set()
    for mk in sorted(root.glob("userland/*/Capsule.mk")):
        text = mk.read_text()
        ns = mk_value("CAPSULE_NAMESPACE", text)
        if ns not in tools:
            continue
        seen.add(ns)
        peers = mk_value("CAPSULE_IPC_PEERS", text)
        if peers != WANT:
            out.append(f"{mk.parent.name}: {ns} sets CAPSULE_IPC_PEERS {peers!r}, not {WANT}")
    out += [f"{ns}: no Capsule.mk carries it" for ns in tools if ns not in seen | unbuilt]
    out += [f"{ns}: UNBUILT, yet a Capsule.mk carries it" for ns in sorted(seen & unbuilt)]
    out += [f"{ns}: UNBUILT, yet no tool tree" for ns in sorted(unbuilt - set(tools))]
    return out


def planted(mk_text, unbuilt=frozenset()):
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        (root / TREES).parent.mkdir(parents=True)
        (root / TREES).write_text('    ToolTree {\n        namespace: "a.tool.x",\n')
        (root / "userland/capsule_x").mkdir(parents=True)
        (root / "userland/capsule_x/Capsule.mk").write_text(mk_text)
        return problems(root, unbuilt)


def self_test():
    ns = "CAPSULE_NAMESPACE := a.tool.x\n"
    assert planted(ns), "a Capsule.mk with no list passed"
    assert planted(ns + "CAPSULE_IPC_PEERS :=\n"), "an empty list passed"
    assert planted(ns + "CAPSULE_IPC_PEERS := vfs_pool installer\n"), "a second peer passed"
    assert planted(ns + "CAPSULE_IPC_PEERS := installer\n"), "another peer passed"
    assert planted("CAPSULE_NAMESPACE := a.other\n"), "a missing tool Capsule.mk passed"
    assert not planted(ns + "CAPSULE_IPC_PEERS := vfs_pool\n")
    assert not planted("CAPSULE_NAMESPACE := a.other\n", {"a.tool.x"}), "an unbuilt tree failed"
    assert planted(ns + "CAPSULE_IPC_PEERS := vfs_pool\n", {"a.tool.x"}), "a built UNBUILT passed"
    assert planted(ns + "CAPSULE_IPC_PEERS :=\n", {"a.tool.x"}), "an UNBUILT capsule unchecked"
    assert planted("CAPSULE_NAMESPACE := a.other\n", {"a.tool.x", "a.tool.y"}), "a stale UNBUILT"
    print("tool-peers: self-test passed")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--root", type=Path, default=Path("."), help="repository root")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    found = problems(args.root)
    for p in found:
        print(f"tool-peers: {p}", file=sys.stderr)
    print(f"tool-peers: {len(found)} problems")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
