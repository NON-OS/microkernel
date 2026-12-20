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
"""Measure ring 0 per module and per profile.

    python3 -m tools.nonos_tcb measure --profile x86_64-core --out DIR
    python3 -m tools.nonos_tcb report DIR [DIR ...] [--dead FILE]
    python3 -m tools.nonos_tcb delta [--base REV] [--block]

`measure` builds one profile into DIR and keeps its dep-info, symbols and
DWARF; `report` reads one DIR per profile and prints the modules side by
side, the crates linked, and with --dead writes the files and functions
that left no machine code in any of them; `delta` is the budget of a
change, from git alone."""

import argparse
import sys
from pathlib import Path

from . import delta, measure, profiles, report

COLUMNS = ("code", "live", "bytes")


def table(measured):
    rows = {}
    for i, p in enumerate(measured):
        for mod, vals in p.modules().items():
            rows.setdefault(mod, [[0, 0, 0] for _ in measured])[i] = vals
    head = "".join(f" | {p.name:>26}" for p in measured)
    print(f"[tcb] {'module':32}{head}")
    print(f"[tcb] {'':32}" + " | ".join([""] + [" ".join(f"{c:>8}" for c in COLUMNS)] * len(measured)))
    order = sorted(rows, key=lambda m: -max(v[2] for v in rows[m]))
    for mod in order:
        cells = "".join(" | " + " ".join(f"{v:8}" for v in vals) for vals in rows[mod])
        print(f"[tcb] {mod:32}{cells}")
    totals = [[sum(rows[m][i][k] for m in rows) for k in range(3)] for i in range(len(measured))]
    print(f"[tcb] {'total':32}" + "".join(" | " + " ".join(f"{v:8}" for v in t) for t in totals))


def crates(measured):
    for p in measured:
        print(f"[tcb] crates linked, {p.name}, bytes of machine code:")
        for name, n in sorted(p.crates().items(), key=lambda kv: -kv[1]):
            print(f"[tcb]   {name:32} {n:9}")


def dead(measured, dst):
    files, funcs = report.without_code(measured)
    with open(dst, "w") as f:
        f.write(f"# no machine code in: {', '.join(p.name for p in measured)}\n")
        for rel in files:
            f.write(f"file {rel}\n")
        for rel, first, last, name in funcs:
            f.write(f"fn {rel}:{first}-{last} {name}\n")
    lines = sum(last - first + 1 for _, first, last, _ in funcs)
    print(f"[tcb] no machine code: {len(files)} files, {len(funcs)} functions "
          f"({lines} lines) -> {dst}")


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--root", type=Path, default=Path("."), help="repository root")
    sub = ap.add_subparsers(dest="cmd", required=True)
    m = sub.add_parser("measure")
    m.add_argument("--profile", required=True, choices=[p[0] for p in profiles.PROFILES])
    m.add_argument("--out", type=Path, required=True)
    m.add_argument("--jobs", type=int, default=2)
    r = sub.add_parser("report")
    r.add_argument("dirs", type=Path, nargs="+")
    r.add_argument("--dead", type=Path)
    d = sub.add_parser("delta")
    d.add_argument("--base", default="origin/main")
    d.add_argument("--block", action="store_true", help="fail when ring 0 grows")
    a = ap.parse_args()
    if a.cmd == "delta":
        return delta.run(a.root, a.base, a.block)
    if a.cmd == "measure":
        measure.measure(a.root, profiles.named(a.profile), a.out, a.jobs)
        return 0
    measured = [report.Profile(a.root, d) for d in a.dirs]
    print("[tcb] dev profile [optimized + debuginfo]; code = non-comment lines of files rustc "
          "read, live = lines with machine code, bytes = code of functions written there")
    table(measured)
    crates(measured)
    if a.dead:
        dead(measured, a.dead)
    return 0


if __name__ == "__main__":
    sys.exit(main())
