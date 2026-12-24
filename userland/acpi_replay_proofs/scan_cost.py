#!/usr/bin/env python3
# NONOS Operating System (AGPL-3.0-or-later)
"""The ACPI scan's cost at two commits, on the corpus, on this host.

    python3 userland/acpi_replay_proofs/scan_cost.py [--before REV] [--after REV] [--rounds R] [--runs N]

Each commit is checked out in a worktree of its own and given the same
examples/scan_cost.rs from this checkout, so one program times both
interpreters. Both read this checkout's corpus. --after is HEAD if not given;
--before is the last commit on --after's first-parent line made before the
UTC day of --after began, so with no flags the script compares the start of
today with now. The two are built first, then run in turn R times (9 if
not given), each run timing every step N times (11); a row is the fastest
of all, since the work is the same each time and a slower run is the host
busy elsewhere, and the turns keep either commit from a warmer machine. The figures are a host's, not a boot's: no hardware answers,
and a machine's own clock and CPU differ.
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
CORPUS = HERE / "corpus"
CRATE = Path("userland") / "acpi_replay_proofs"
STEPS = ["load", "reg", "pic", "ini", "inventory"]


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
    """{(machine, step): (microseconds, count)} from the program's rows."""
    out = {}
    for line in text.splitlines()[1:]:
        machine, step, us, count = line.split("\t")
        out[(machine, step)] = (int(us), int(count))
    return out


def change(before, after):
    return "n/a" if before == 0 else f"{(after - before) * 100 / before:+.1f}%"


def compare(before, after):
    """Rows of the comparison: each machine's steps, its total, the corpus total."""
    rows, totals = [], {}
    for key in sorted(before.keys() & after.keys(), key=lambda k: (k[0], STEPS.index(k[1]))):
        (b, bn), (a, an) = before[key], after[key]
        same = "" if bn == an else f"count {bn} -> {an}"
        rows.append((key[0], key[1], b, a, change(b, a), same))
        tb, ta = totals.get(key[0], (0, 0))
        totals[key[0]] = (tb + b, ta + a)
    for machine, (b, a) in sorted(totals.items()):
        rows.append((machine, "total", b, a, change(b, a), ""))
    b, a = sum(t[0] for t in totals.values()), sum(t[1] for t in totals.values())
    rows.append(("corpus", "total", b, a, change(b, a), ""))
    return rows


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
    cmd = [str(program), str(CORPUS), str(runs)]
    return parse(subprocess.run(cmd, check=True, capture_output=True, text=True).stdout)


def fastest(rounds):
    """Each row's fastest round; the count is the first round's."""
    return {key: (min(r[key][0] for r in rounds), rounds[0][key][1]) for key in rounds[0]}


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
    p.add_argument("--runs", type=int, default=11)
    a = p.parse_args(argv)
    root = Path(git(HERE, "rev-parse", "--show-toplevel"))
    after = git(root, "rev-parse", a.after)
    before = git(root, "rev-parse", a.before) if a.before else start_of_day(root, after)
    with tempfile.TemporaryDirectory(prefix="scan-cost-") as tmp:
        work = Path(tmp)
        programs = (build(root, before, work), build(root, after, work))
        b, n = measure(programs, max(a.rounds, 1), a.runs)
    print(f"before {before[:12]}  after {after[:12]}  microseconds, fastest of {a.rounds} rounds of {a.runs} runs")
    print("machine\tstep\tbefore\tafter\tchange\tnote")
    for row in compare(b, n):
        print("\t".join(str(c) for c in row))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
