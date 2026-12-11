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
"""Keep ThreadRedirect (capability bit 50) off every release image.

The bit lets a thread of a process be entered at a handler (ADR 0002). A
release image grants it to no capsule: it may appear only in
CAPSULE_DEV_OPTIONAL_CAPS, which the development seal alone adds, and the
kernel may name it only in src/userspace/tool_capsules/dev_tools.rs, under
nonos-dev-attest. This fails when any Capsule.mk carries the bit in its
required caps, optional caps or ceiling, when tools/nix/capsules.json carries
it for any capsule, or when another tool list names it. --self-test checks
the verdicts on made-up input.
"""

import argparse
import json
import re
import sys
from pathlib import Path

BIT = 50
KEYS = ("CAPSULE_REQUIRED_CAPS", "CAPSULE_OPTIONAL_CAPS", "CAPSULE_CAPS_CEILING")
FIELDS = ("required_caps", "optional_caps", "caps_ceiling")
TOOL_LISTS = "src/userspace/tool_capsules"
DEV_LIST = "dev_tools.rs"
DEV_GATE = 'cfg(feature = "nonos-dev-attest")'


def has_bit(value):
    return bool(value) and (int(value, 0) >> BIT) & 1 == 1


def mk_problems(name, text):
    out = []
    for key in KEYS:
        m = re.search(rf"^{key}\s*:=\s*(0[xX][0-9A-Fa-f]+|\d+)", text, re.M)
        if m and has_bit(m.group(1)):
            out.append(f"{name}: {key} carries ThreadRedirect; use CAPSULE_DEV_OPTIONAL_CAPS")
    return out


def catalogue_problems(rows):
    return [f"capsules.json: {r['slug']} {f} carries ThreadRedirect"
            for r in rows for f in FIELDS if has_bit(r.get(f) or "")]


def list_problems(name, text):
    if "ThreadRedirect" not in text:
        return []
    if name != DEV_LIST:
        return [f"{TOOL_LISTS}/{name}: names ThreadRedirect outside {DEV_LIST}"]
    if DEV_GATE not in text:
        return [f"{TOOL_LISTS}/{name}: names ThreadRedirect with no {DEV_GATE}"]
    return []


def problems(root):
    out = []
    for mk in sorted(root.glob("userland/*/Capsule.mk")):
        out += mk_problems(mk.parent.name, mk.read_text())
    out += catalogue_problems(json.loads((root / "tools/nix/capsules.json").read_text()))
    for rs in sorted((root / TOOL_LISTS).glob("*.rs")):
        out += list_problems(rs.name, rs.read_text())
    return out


def self_test():
    assert mk_problems("a", "CAPSULE_OPTIONAL_CAPS := 0x4000000000100\n")
    assert mk_problems("a", "CAPSULE_CAPS_CEILING := 0x400000000015D\n")
    assert not mk_problems("a", "CAPSULE_OPTIONAL_CAPS := 0x100\nCAPSULE_DEV_OPTIONAL_CAPS := 0x4000000000000\n")
    assert catalogue_problems([{"slug": "a", "required_caps": "0x4000000000018"}])
    assert not catalogue_problems([{"slug": "a", "optional_caps": "0x100", "caps_ceiling": ""}])
    assert list_problems("spec.rs", "Capability::ThreadRedirect")
    assert list_problems(DEV_LIST, "Capability::ThreadRedirect")
    assert not list_problems(DEV_LIST, f"#[{DEV_GATE}]\nCapability::ThreadRedirect")
    print("thread-redirect-cap: self-test passed")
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
        print(f"thread-redirect-cap: {p}", file=sys.stderr)
    print(f"thread-redirect-cap: {len(found)} problems")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
