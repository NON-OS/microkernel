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
"""nonos_build_budget: build NONOS as a small machine would and hold the
times and memory to the budget.

  run   --out RECORD [--phase P]... [--cores N] [--mem-gib G] [--set K=V]...
        measure each phase of budget.json, as N CPUs with G GiB would
  check RECORD   exit 1 when the record passes budget.json limits
  table BEFORE AFTER   the two records side by side, in Markdown"""

import argparse
import json
import os
import subprocess
import sys

from . import budget

HERE = os.path.dirname(os.path.abspath(__file__))
BUDGET = os.path.join(HERE, "budget.json")


def commit():
    try:
        return subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        return ""


def main(argv=None):
    ap = argparse.ArgumentParser(prog="build-budget", description=__doc__.split("\n\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("--out", required=True)
    r.add_argument("--phase", action="append", choices=budget.PHASES)
    r.add_argument("--cores", type=int, default=4)
    r.add_argument("--mem-gib", type=float, default=8)
    r.add_argument("--set", action="append", default=[], metavar="KEY=VALUE")
    r.add_argument("--budget", default=BUDGET)
    c = sub.add_parser("check")
    c.add_argument("record")
    c.add_argument("--budget", default=BUDGET)
    t = sub.add_parser("table")
    t.add_argument("before")
    t.add_argument("after")
    a = ap.parse_args(argv)

    if a.cmd == "table":
        print(budget.table(budget.load(a.before), budget.load(a.after)))
        return 0
    plan = budget.load(a.budget)
    if a.cmd == "check":
        problems = budget.judge(budget.load(a.record), plan["limits"])
        for p in problems:
            print(f"build-budget: {p}")
        print(f"build-budget: {'over budget' if problems else 'within budget'}")
        return 1 if problems else 0
    values = dict(kv.split("=", 1) for kv in a.set)
    record = {"commit": commit(), "cores": a.cores, "mem_gib": a.mem_gib}
    for name in a.phase or budget.PHASES:
        record[name] = budget.run_phase(plan["phases"][name], values, a.cores, int(a.mem_gib * budget.GIB))
        print(f"build-budget: {name}: {json.dumps(record[name])}", flush=True)
    with open(a.out, "w") as f:
        json.dump(record, f, indent=1)
        f.write("\n")
    problems = budget.judge(record, plan["limits"])
    for p in problems:
        print(f"build-budget: {p}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
