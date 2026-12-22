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
"""The grading of another agent stack, by the grader the forge's own
agents face: each project's prompt, grade and sealed tests copied into a
suite, the tree the stack wrote laid out as that project's reference, and
`forge bench-check` run over it. A project counts when its reference
passes every sealed test in the box; nothing the stack says is taken."""

import json
import os
import re
import shutil

VERDICT = re.compile(r"^(\S+)\s+reference (passes|fails) bare (passes|fails)$")


def read_grade(benchmark, project):
    with open(os.path.join(benchmark, project, "GRADE")) as f:
        return f.read().strip()


def projects(benchmark, only="", tier=""):
    """The projects of `benchmark` in order: those named in the comma list
    `only`, else all, then those whose GRADE is `tier` when one is given. A
    name the benchmark lacks raises, so a typo never shrinks a run."""
    names = sorted(d for d in os.listdir(benchmark) if os.path.isfile(os.path.join(benchmark, d, "PROMPT")))
    asked = [p for p in only.split(",") if p]
    unknown = sorted(set(asked) - set(names))
    if unknown:
        raise SystemExit(f"agent-stacks: the benchmark has no project {', '.join(unknown)}")
    chosen = [p for p in names if p in asked] if asked else names
    if tier:
        chosen = [p for p in chosen if read_grade(benchmark, p) == tier]
    if not chosen:
        raise SystemExit("agent-stacks: no project matches")
    return chosen


def layout(benchmark, projects, trees, suite):
    """Write `suite`: for each project its PROMPT, GRADE and tests from
    `benchmark`, and as its reference the tree in `trees`."""
    shutil.rmtree(suite, ignore_errors=True)
    for p in projects:
        src, dst = os.path.join(benchmark, p), os.path.join(suite, p)
        os.makedirs(dst)
        for name in ("PROMPT", "GRADE"):
            shutil.copy(os.path.join(src, name), dst)
        shutil.copytree(os.path.join(src, "tests"), os.path.join(dst, "tests"))
        shutil.copytree(os.path.join(trees, p), os.path.join(suite, "reference", p))


def verdicts(output):
    """{project: passed} from what bench-check printed, pass or fail alike;
    a project it printed nothing for is absent, and counted as not passed."""
    return {m[1]: m[2] == "passes" for m in map(VERDICT.match, output.splitlines()) if m}


def table(stack, grades, passed, seconds):
    """Per tier and in all: projects passed of projects run, and the median
    seconds the stack took on a project."""
    tiers = {}
    for p, tier in grades.items():
        t = tiers.setdefault(tier, [0, 0])
        t[0] += passed.get(p, False)
        t[1] += 1
    out = ["| Stack | Tier | Passed | Rate |", "|---|---|---|---|"]
    for tier in sorted(tiers):
        n, of = tiers[tier]
        out.append(f"| {stack} | {tier} | {n} of {of} | {100 * n / of:.1f}% |")
    n, of = sum(t[0] for t in tiers.values()), sum(t[1] for t in tiers.values())
    if of:
        out.append(f"| {stack} | all | {n} of {of} | {100 * n / of:.1f}% |")
    s = sorted(seconds.values())
    tail = f"\nMedian seconds a project: {s[len(s) // 2]:.0f} over {len(s)} projects.\n" if s else "\n"
    return "\n".join(out) + "\n" + tail


def save(out, facts, grades, passed, seconds):
    """OUT/verdicts.json: what a run measured, for merge.py to join runs."""
    with open(os.path.join(out, "verdicts.json"), "w") as f:
        json.dump({"facts": facts, "grades": grades, "passed": passed, "seconds": seconds}, f, indent=1)
