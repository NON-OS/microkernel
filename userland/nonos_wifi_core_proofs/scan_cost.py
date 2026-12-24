#!/usr/bin/env python3
# NONOS Operating System (AGPL-3.0-or-later)
"""The Wi-Fi background scan's host cost at two commits.

    python3 userland/nonos_wifi_core_proofs/scan_cost.py [--before REV] [--after REV] [--rounds R] [--runs N]

Each commit is checked out in a worktree of its own and given the same
examples/scan_cost.rs from this checkout, so one program times both.
--after is HEAD if not given; --before is the last commit on --after's
first-parent line made before the UTC day of --after began, so with no
flags the script compares the start of today with now. The two are built
first, then run in turn R times (9 if not given), each run timing every
step N times (21); a row is the fastest of all, since the work is the same
each time and a slower run is the host busy elsewhere. The figures are a
host's, not a boot's: no radio answers, and the air waits are left out.
"""

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
EXAMPLE = HERE / "examples" / "scan_cost.rs"
CRATE = Path("userland") / "nonos_wifi_core_proofs"
STEPS = ["beacons", "sweep", "encode"]


def git(root, *args):
    env = dict(os.environ, TZ="UTC")
    out = subprocess.run(["git", "-C", str(root), *args], env=env, check=True, capture_output=True, text=True)
    return out.stdout.strip()


def start_of_day(root, rev):
    day = git(root, "show", "-s", "--format=%cd", "--date=format-local:%Y-%m-%d", rev)
    found = git(root, "rev-list", "-1", "--first-parent", f"--before={day}T00:00:00Z", rev)
    if not found:
        raise SystemExit(f"scan_cost: no commit before {day} under {rev}")
    return found


def parse(text):
    """{step: (nanoseconds, count)} from the program's rows."""
    out = {}
    for line in text.splitlines()[1:]:
        step, ns, count = line.split("\t")
        out[step] = (int(ns), int(count))
    return out


def change(before, after):
    return "n/a" if before == 0 else f"{(after - before) * 100 / before:+.1f}%"


def compare(before, after):
    """Rows of the comparison: each step in scan order, then the total."""
    rows, tb, ta = [], 0, 0
    for step in [s for s in STEPS if s in before and s in after]:
        (b, bn), (a, an) = before[step], after[step]
        rows.append((step, b, a, change(b, a), "" if bn == an else f"count {bn} -> {an}"))
        tb, ta = tb + b, ta + a
    rows.append(("total", tb, ta, change(tb, ta), ""))
    return rows


def fastest(rounds):
    """Each row's fastest round; the count is the first round's."""
    return {key: (min(r[key][0] for r in rounds), rounds[0][key][1]) for key in rounds[0]}


def build(root, rev, work):
    """The scan_cost program of REV, built from this checkout's example."""
    tree = work / rev[:12]
    git(root, "worktree", "add", "--detach", str(tree), rev)
    try:
        crate = tree / CRATE
        (crate / "examples").mkdir(exist_ok=True)
        shutil.copy(EXAMPLE, crate / "examples" / "scan_cost.rs")
        target = work / f"target-{rev[:12]}"
        env = dict(os.environ, CARGO_TARGET_DIR=str(target))
        cmd = ["cargo", "build", "-q", "--release", "--offline", "--example", "scan_cost"]
        subprocess.run(cmd, cwd=crate, env=env, check=True)
        return target / "release" / "examples" / "scan_cost"
    finally:
        git(root, "worktree", "remove", "--force", str(tree))


def run(program, runs):
    return parse(subprocess.run([str(program), str(runs)], check=True, capture_output=True, text=True).stdout)


def measure(programs, rounds, runs):
    """The two programs run in turn, ABAB, so neither gets the warmer machine."""
    seen = ([], [])
    for _ in range(rounds):
        for i, program in enumerate(programs):
            seen[i].append(run(program, runs))
    return fastest(seen[0]), fastest(seen[1])


def main(argv):
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--before")
    p.add_argument("--after", default="HEAD")
    p.add_argument("--rounds", type=int, default=9)
    p.add_argument("--runs", type=int, default=21)
    a = p.parse_args(argv)
    root = Path(git(HERE, "rev-parse", "--show-toplevel"))
    after = git(root, "rev-parse", a.after)
    before = git(root, "rev-parse", a.before) if a.before else start_of_day(root, after)
    with tempfile.TemporaryDirectory(prefix="wifi-scan-cost-") as tmp:
        work = Path(tmp)
        programs = (build(root, before, work), build(root, after, work))
        b, n = measure(programs, max(a.rounds, 1), a.runs)
    print(f"before {before[:12]}  after {after[:12]}  nanoseconds, fastest of {a.rounds} rounds of {a.runs} runs")
    print("step\tbefore\tafter\tchange\tnote")
    for row in compare(b, n):
        print("\t".join(str(c) for c in row))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
