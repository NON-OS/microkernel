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
"""List every holder of LocalSign (bit 33) and fail on one more or one fewer
(ADR 0006, the entry page of the plan). The holders are the three kinds of
the holder token, each with its spawn site and its Capsule.mk (the install
role of the Linux personality, the Terminal, spawn_proof), and the two
registered tools, cc-test and rustc-test, whose entries ask it through
tool_start_caps. A Capsule.mk, a row of the release or development
catalogue, a file of src/ that names the bit (the enum variant, the const
LOCAL_SIGN or a shift by 33) or a registry entry past this list fails, as
does a fourth holder kind. --self-test plants one more of each in a copy.
"""

import argparse
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from tool_entries import LOCAL_SIGN, catalogue, dev_catalogue, entries, load, mk_fields  # noqa: E402

KIND = "src/security/local_build/holder_kind.rs"
# Holder kind: (spawn site that grants the bit, Capsule.mk, release slug or None).
KINDS = {
    "LinuxInstall": ("src/userspace/capsule_linux/roles.rs", "userland/capsule_linux/Capsule.mk", "linux"),
    "Terminal": ("src/userspace/capsule_terminal/spawn.rs", "userland/capsule_terminal/Capsule.mk", None),
    "SpawnProof": ("src/userspace/capsule_spawn_proof/spawn.rs",
                   "userland/capsule_spawn_proof/Capsule.mk", "spawn-proof"),
}
# Registered tool: its Capsule.mk; the site is tool_start_caps.
TOOLS = {"tool.cc-test": "userland/capsule_cc_test/Capsule.mk",
         "tool.rustc-test": "userland/capsule_rustc_test/Capsule.mk"}
START = "src/userspace/tool_capsules/start_caps.rs"
# Development catalogue rows whose seal adds the bit: Terminal and the tools.
DEV_ROWS = {"terminal", "cc-test", "rustc-test"}
# Files that read the bit of a caller, define or export its const, or clear
# it in the mask of the install words, and grant it to no one.
LB = "src/security/local_build"
READERS = {f"{LB}/start_check.rs", f"{LB}/start_rule.rs", f"{LB}/rules_admit.rs", f"{LB}/rules.rs",
           f"{LB}/sign_mask.rs", "src/syscall/caps/checks/install_status.rs", "src/syscall/caps/checks/system.rs"}
NAMED = re.compile(r"Capability::LocalSign\b|\bLocalSign\.bit\(\)|Self::LocalSign\b|\bLOCAL_SIGN\b|<<\s*33\b")


def read(root: Path) -> dict:
    tree = load(root)
    for p in sorted((root / "src").rglob("*.rs")):
        if not str(p.relative_to(root)).startswith("src/capabilities/"):
            tree[str(p.relative_to(root))] = p.read_text()
    return tree


def holders(tree: dict) -> list:
    """Each holder as a line, and each problem prefixed with '!'."""
    out, want_mk = [], {}
    body = tree.get(KIND, "").split("enum HolderKind", 1)[-1].split("}")[0]
    variants = re.findall(r"^\s*(\w+),\s*$", body, re.M)
    for v in variants:
        if v not in KINDS:
            out.append(f"!holder kind {v} past the list")
    for kind, (site, mk, _) in KINDS.items():
        out.append(f"holder kind {kind}: {site}, {mk}")
        if kind not in variants:
            out.append(f"!holder kind {kind} is gone")
        want_mk[mk] = kind
    asked = sorted(n for _, n, _, caps in entries(tree) if re.search(r"\btool_start_caps\b", caps))
    for name in asked:
        out.append(f"registered tool {name}: {START}" if name in TOOLS else f"!{name} asks tool_start_caps")
    out += [f"!registered tool {n} is gone" for n in TOOLS if n not in asked]
    want_mk.update({mk: n for n, mk in TOOLS.items()})
    for path in (p for p in tree if p.endswith("/Capsule.mk")):
        held = any(v & LOCAL_SIGN for v in mk_fields(tree[path]).values())
        if held and path not in want_mk:
            out.append(f"!{path} carries LocalSign past the list")
        if not held and path in want_mk:
            out.append(f"!{path} no longer carries LocalSign")
    release = {k[2] for k in KINDS.values() if k[2]}
    for row in catalogue(tree):
        held = any(int(row.get(f) or "0", 16) & LOCAL_SIGN for f in ("required_caps", "optional_caps", "caps_ceiling"))
        if held != (row["slug"] in release):
            out.append(f"!capsules.json: {row['slug']} {'carries' if held else 'lost'} LocalSign")
    for row in dev_catalogue(tree):
        held = bool(int(row.get("dev_optional_caps") or "0", 16) & LOCAL_SIGN)
        if held != (row["slug"] in DEV_ROWS):
            out.append(f"!capsules-dev.json: {row['slug']} {'carries' if held else 'lost'} LocalSign")
    sites = {k[0] for k in KINDS.values()} | {START}
    for path in (p for p in tree if p.startswith("src/") and NAMED.search(tree[p])):
        if path not in sites | READERS:
            out.append(f"!{path} names LocalSign past the list")
    out += [f"!{s} no longer names LocalSign" for s in sorted(sites) if not NAMED.search(tree.get(s, ""))]
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--root", type=Path, default=Path("."))
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    tree = read(args.root)
    if args.self_test:
        from cap_audit_local_sign_plants import self_test  # noqa: E402
        return self_test(tree, holders)
    found = holders(tree)
    for line in found:
        print(f"cap-audit-local-sign: {line.lstrip('!')}", file=sys.stderr if line[0] == "!" else sys.stdout)
    bad = [line for line in found if line[0] == "!"]
    print(f"cap-audit-local-sign: {len(found) - len(bad)} holders, {len(bad)} problems")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
