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
"""One CMP-AGT table from runs made apart, as a run under a time cap is
made one tier at a time: the verdicts.json of each run joined and given
the table of a single run. Runs whose settings differ are refused, since
their figures cannot share a row, and a project in two runs is refused.

    python3 benchmarks/agent-stacks/merge.py OUT_T1 OUT_T2 ... > summary.md"""

import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import grade  # noqa: E402

# The settings every joined run must share.
SAME = ("goose", "model", "llama.cpp", "timeout s", "max turns", "context", "threads")


def merge(runs):
    """(the facts the runs share, with each commit and date, and the
    table); SystemExit when runs differ in a setting or share a project."""
    grades, passed, seconds, first = {}, {}, {}, runs[0]["facts"]
    for r in runs:
        differ = [k for k in SAME if r["facts"].get(k) != first.get(k)]
        if differ:
            raise SystemExit(f"merge: the runs differ in {', '.join(differ)}")
        twice = sorted(set(grades) & set(r["grades"]))
        if twice:
            raise SystemExit(f"merge: {', '.join(twice)} is in two runs")
        grades.update(r["grades"])
        passed.update(r["passed"])
        seconds.update(r["seconds"])
    facts = {k: first[k] for k in SAME if k in first}
    facts["runs"] = "; ".join(f"{r['facts'].get('commit', '?')[:9]} {r['facts'].get('date', '?')}" for r in runs)
    return facts, grade.table("goose", grades, passed, seconds)


def main(argv):
    if not argv:
        sys.exit(__doc__.rsplit("\n", 1)[-1].strip())
    runs = []
    for out in argv:
        with open(os.path.join(out, "verdicts.json")) as f:
            runs.append(json.load(f))
    facts, table = merge(runs)
    print("# CMP-AGT run, joined\n\n" + "".join(f"- {k}: {v}\n" for k, v in facts.items()) + "\n" + table)


if __name__ == "__main__":
    main(sys.argv[1:])
