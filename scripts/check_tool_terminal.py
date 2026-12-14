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
"""A tool a Terminal starts is started by the person at it (ADR 0006, the
hold page of the plan): tool_parent admits a parent installed with the
Terminal holder, by spawn site, on the assumption that only a person drives
the input of a Terminal. This keeps the builds that break the assumption
apart from the tool features: no make target builds a scripted Terminal
(agentproof-headless, nonos-autorun-selftest) beside a kernel with the
feature of a registered tool (cc-test, rustc-test, go-test of
local_sign_sites.py), no committed catalogue
builds a scripted Terminal, and tools/nix/config.nix refuses the pair for
the copy a Gauntlet job writes. The lines handed to a Terminal to run are
held apart from the tool trees too (tool_terminal_lines.py).
"""

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from local_sign_sites import TOOLS as REGISTERED  # noqa: E402
from tool_terminal_lines import handed  # noqa: E402

SCRIPTED = ("agentproof-headless", "nonos-autorun-selftest")
TOOLS = tuple(f"nonos-capsule-{name.removeprefix('tool.')}" for name in REGISTERED)
SETS = re.compile(r"terminal_CARGO_FEATURES=(\S+)")
BUILDS = re.compile(r"nonos_kernel_build,[^,]*,([^)\s]+)|--features\s+(\S+)")
# The config.nix assert, as the Gauntlet copy meets it.
NIX = ('assert lib.assertMsg (!(lib.any (e: e.slug == "terminal"',
       '[ "agentproof-headless" "nonos-autorun-selftest" ])',
       '(builtins.fromJSON (builtins.readFile (root + "/tools/nix/capsules.json")))',
       '&& lib.any (f: builtins.elem f enabled) [ ' + " ".join(f'"{t}"' for t in TOOLS) + ' ]))')


def closure(features: dict, names) -> set:
    out, todo = set(), list(names)
    while todo:
        f = todo.pop()
        if f in features and f not in out:
            out.add(f)
            todo.extend(features[f])
    return out


def blocks(text: str):
    """Each rule of a makefile: its target line and its recipe."""
    out, cur = [], None
    for line in text.splitlines():
        if line and not line[0].isspace() and ":" in line and not line.startswith("#"):
            cur = [line]
            out.append(cur)
        elif cur is not None:
            cur.append(line)
    return ["\n".join(b) for b in out]


def scripted_builds(root: Path) -> list:
    out = []
    features = tomllib.loads((root / "Cargo.toml").read_text())["features"]
    out += [f"Cargo.toml has no feature {t}" for t in TOOLS if t not in features]
    for mk in sorted(root.glob("mk/*.mk")):
        for block in blocks(mk.read_text()):
            sets = [f for m in SETS.findall(block) for f in m.split(",") if f in SCRIPTED]
            if not sets:
                continue
            named = [f for m in BUILDS.findall(block) for f in (m[0] or m[1]).split(",")]
            held = sorted(closure(features, named) & set(TOOLS))
            if held:
                head = block.splitlines()[0].split(":")[0]
                out.append(f"{mk.relative_to(root)}: {head} builds {sets[0]} beside {held[0]}")
    for e in json.loads((root / "tools/nix/capsules.json").read_text()):
        if e["slug"] == "terminal":
            out += [f"capsules.json builds the Terminal with {s}" for s in SCRIPTED
                    if s in e.get("cargo_features", "")]
    nix = re.sub(r"\s+", " ", (root / "tools/nix/config.nix").read_text())
    out += [f"config.nix lacks {n[:48]}" for n in NIX if re.sub(r"\s+", " ", n) not in nix]
    return out


def problems(root: Path) -> list:
    return scripted_builds(root) + handed(root)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--root", type=Path, default=Path("."))
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        from tool_terminal_fixture import self_test  # noqa: E402
        return self_test(problems)
    found = problems(args.root)
    for p in found:
        print(f"tool-terminal: {p}")
    print(f"tool-terminal: {len(found)} problems")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
