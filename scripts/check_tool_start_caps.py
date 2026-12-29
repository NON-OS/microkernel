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
"""Keep LocalSign (bit 33) and ProcessSpawn (bit 44) of a registry entry on
development images alone (ADR 0006, the entry page of the plan). An entry
under src/userspace/tool_capsules may reach either bit only through
tool_start_caps(), under a cfg that holds it to nonos-dev-attest (the
feature, or a term of all(); not(), any() and no cfg fail); tool_start_caps
is the pair, in a module the same gate holds. Any other code of a tool list
names either bit only inside a block or item such a cfg opens, and no tool
list writes either bit as a number, a literal or a shift. The agent alone
asks ProcessSpawn alone, through tool_box_cap() held the same way. A tool program
carries them only in CAPSULE_DEV_OPTIONAL_CAPS, which the development seal
alone reads: never in the required caps, optional caps or ceiling of its
Capsule.mk, nor in the release catalogue. Each release tool row of the
catalogue that offers either bit is listed, and the install mask must strip
both from every tool namespace on a release kernel (tool_release_mask.py).
--self-test plants each of those in a copy of the tree.
"""

import argparse
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from tool_code import flat  # noqa: E402
from local_sign_sites import TOOLS as REGISTERED  # noqa: E402
from tool_entries import BITS, PROCESS_SPAWN, TOOL_LISTS, catalogue, code, entries, load, mk_fields  # noqa: E402
from tool_gates import BIT_NAMES, gated_at, number_bits, positive_gate  # noqa: E402
from tool_release_mask import mask_problems, named, offers  # noqa: E402
from tool_release_strip import STRIP, strip_problems  # noqa: E402

START = f"{TOOL_LISTS}/start_caps.rs"
# The one tool that asks ProcessSpawn alone, for the Linux box (box_cap.rs).
BOX = f"{TOOL_LISTS}/box_cap.rs"
BOX_BODY = "pub(super) const fn tool_box_cap() -> u64 { Capability::ProcessSpawn.bit() }"
BOX_TOOL, BOX_MK = "tool.agent", "userland/tool_agent/Capsule.mk"
MOD = f"{TOOL_LISTS}/mod.rs"
BODY = 'pub(super) const fn tool_start_caps() -> u64 { Capability::LocalSign.bit() | Capability::ProcessSpawn.bit() }'
# Capsule.mk to slug of each registered tool, from the one list of them.
TOOLS = {mk: name.removeprefix("tool.") for name, mk in REGISTERED.items()}


def list_problems(tree: dict) -> list:
    out = []
    for path, name, cfg, caps in entries(tree):
        named = BIT_NAMES.search(caps)
        if named:
            out.append(f"{path}: {name} names {named.group(1)} other than through tool_start_caps")
        if "tool_start_caps" in caps and not positive_gate(cfg):
            out.append(f"{path}: {name} reaches tool_start_caps outside a nonos-dev-attest gate")
        if "tool_box_cap" in caps and (name != BOX_TOOL or not positive_gate(cfg)):
            out.append(f"{path}: {name} reaches tool_box_cap, the cap of {BOX_TOOL} on a development kernel")
    for path in (p for p in tree if p.startswith(TOOL_LISTS + "/") and p not in (START, BOX, STRIP)):
        text = code(tree[path])
        for m in BIT_NAMES.finditer(text):
            if not gated_at(text, m.start()):
                out.append(f"{path}: names {m.group(1)} outside a nonos-dev-attest gate")
        if number_bits(text):
            out.append(f"{path}: writes LocalSign or ProcessSpawn as a number")
    if BODY not in flat(tree.get(START, "")):
        out.append(f"{START}: tool_start_caps is not the pair")
    mod = flat(tree.get(MOD, ""))
    gated = re.search(r'#\[cfg\(all\(feature = "nonos-dev-attest", [^\]]*\]\s*mod start_caps;', mod)
    if not gated:
        out.append(f"{MOD}: start_caps is not held to nonos-dev-attest")
    if BOX_BODY not in flat(tree.get(BOX, "")) or len(BIT_NAMES.findall(code(tree.get(BOX, "")))) != 1:
        out.append(f"{BOX}: tool_box_cap is not ProcessSpawn alone")
    if not re.search(r'#\[cfg\(all\(feature = "nonos-dev-attest", [^\]]*\]\s*mod box_cap;', mod):
        out.append(f"{MOD}: box_cap is not held to nonos-dev-attest")
    return out


def manifest_problems(tree: dict) -> list:
    out = []
    for path, bits in [*((mk, BITS) for mk in TOOLS), (BOX_MK, PROCESS_SPAWN)]:
        fields = mk_fields(tree.get(path, ""))
        for key, value in fields.items():
            if key != "CAPSULE_DEV_OPTIONAL_CAPS" and value & BITS:
                out.append(f"{path}: {key} carries LocalSign or ProcessSpawn")
        if fields.get("CAPSULE_DEV_OPTIONAL_CAPS") != bits:
            alone = "ProcessSpawn alone" if bits == PROCESS_SPAWN else "LocalSign and ProcessSpawn"
            out.append(f"{path}: CAPSULE_DEV_OPTIONAL_CAPS is not {alone}")
    for row in catalogue(tree):
        if row["slug"] in (*TOOLS.values(), BOX_TOOL.removeprefix("tool.")):
            for f in ("required_caps", "optional_caps", "caps_ceiling"):
                if int(row.get(f) or "0", 16) & BITS:
                    out.append(f"capsules.json: {row['slug']} {f} carries LocalSign or ProcessSpawn")
    return out


def problems(tree: dict) -> list:
    return list_problems(tree) + manifest_problems(tree) + strip_problems(tree) + mask_problems(tree)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--root", type=Path, default=Path("."))
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        from tool_start_caps_plants import self_test  # noqa: E402
        return self_test(args.root, problems)
    tree = load(args.root)
    for slug, bits in offers(tree):
        print(f"tool-start-caps: release tool {slug} offers {named(bits)}, taken at install")
    found = problems(tree)
    for p in found:
        print(f"tool-start-caps: {p}", file=sys.stderr)
    print(f"tool-start-caps: {len(found)} problems")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
