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
"""Hold each tool of a registry entry to its Capsule.mk and, for a
development-only capsule, to the gates that keep it off a release image.

An entry under src/userspace/tool_capsules names the same service and reply
ports, reply inbox and binary as the one Capsule.mk that serves its name, so
the kernel delivers to the port the capsule listens on and no other capsule
owns it. A capsule make reads as development-only (CAPSULE_DEV_ONLY not
blank, in any form of assignment; a form the reader does not know counts) is
entered under cfg(all(nonos-dev-attest, its feature)), its row in
baked_apps.rs is under the same cfg, and tools/nix/config.nix holds its
feature to development images. Each half of a gate is checked, as a
feature alone builds in a kernel with no development attestation.
"""

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from tool_entry_gates_scan import baked, capsules, dev_cfg, dev_features, entries  # noqa: E402


def problems(root: Path) -> list[str]:
    mks, rows, held = capsules(root), baked(root), dev_features(root)
    out = []
    for e in entries(root):
        where = f"{e['file']}: {e['name']}"
        owners = mks.get(e["name"], [])
        if len(owners) != 1:
            out.append(f"{where} is served by {len(owners)} Capsule.mk, not one")
            continue
        mk = owners[0]
        for key in ("port", "reply", "rport", "bin"):
            if e[key] != mk[key]:
                out.append(f"{where} has {key} {e[key]}, {mk['dir']}/Capsule.mk {mk[key]}")
        if not mk["dev_only"]:
            continue
        gate = dev_cfg(mk["feature"])
        if e["cfg"] != f"#[cfg({gate})]":
            out.append(f"{where} is entered under {e['cfg'] or 'no cfg'}, not cfg({gate})")
        if e["name"] not in rows:
            out.append(f"{where} has no row in baked_apps.rs")
        elif rows[e["name"]] != gate:
            out.append(f"{where} has baked_apps cfg({rows[e['name']]}), not cfg({gate})")
        if mk["feature"] not in held:
            out.append(f"{where}: config.nix does not hold {mk['feature']} to development images")
    return out


def check(root: Path) -> int:
    found = problems(root)
    for p in found:
        print(f"tool-entry-gates: {p}")
    print(f"tool-entry-gates: {len(entries(root))} entries, {len(found)} problems")
    return 1 if found else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--root", type=Path, default=Path(__file__).resolve().parent.parent)
    ap.add_argument("--self-test", action="store_true", help="prove the check bites")
    args = ap.parse_args()
    if args.self_test:
        from tool_entry_gates_selftest import self_test  # noqa: E402
        return self_test(check, args.root)
    return check(args.root)


if __name__ == "__main__":
    sys.exit(main())
