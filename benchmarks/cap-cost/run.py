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
"""The cost of the capability calls the kernel makes around its core, before
and after a change to them, on this machine (host only, no boot).

    python3 benchmarks/cap-cost/run.py [--before REV] [--after REV] [--runs 31] [--no-pin]

For each of the two commits it takes src/capabilities/core out of git into
target/cap-cost/<build>/core beside a copy of cap_cost.rs and builds it with
rustc, the before one with `--cfg cap_cost_before`, then runs the two in
turn RUNS times each, pinned to CPU 0 when taskset is there. It prints the
machine, the two commits, and per case the fastest and the median of the p50
of each run, and the change in each. BEFORE defaults to the commit before the
core was first given room ahead of its allocations (392a4b2dc2), AFTER to
HEAD."""

import argparse
import os
import platform
import re
import shutil
import statistics
import subprocess
import sys
import tarfile
import io

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
OUT = os.path.join(ROOT, "target", "cap-cost")
CORE = "src/capabilities/core"
BEFORE = "392a4b2dc2^"
LINE = re.compile(r"^(before|after) (.+): p50=(\d+) p90=(\d+) n=(\d+) host$")


def parse(text, build):
    """The p50 of each case of one run of the `build` binary, in order. A
    line that is not a figure of that build, or a run with none, fails."""
    got = {}
    for line in text.splitlines():
        m = LINE.match(line)
        if not m or m.group(1) != build:
            raise ValueError(f"not a {build} figure: {line!r}")
        got[m.group(2)] = int(m.group(3))
    if not got:
        raise ValueError(f"the {build} run printed no figure")
    return got


def table(before, after):
    """Markdown rows: each case, the fastest and the median p50 of each
    build over its runs, and the change in each. The fastest run is the one
    least disturbed by the rest of the machine; the median is beside it so a
    change that only the fastest run shows can be seen as such. `before` and
    `after` map a case to its p50 per run."""
    rows = [
        "| Case | Before p50 ns, fastest / median | After p50 ns, fastest / median | Change, fastest | Change, median |",
        "|---|---|---|---|---|",
    ]
    for case in after:
        b, a = before.get(case, []), after[case]
        if not b:
            raise ValueError(f"no before figure for {case!r}")
        cells = [case, f"{min(b)} / {statistics.median(b):g}", f"{min(a)} / {statistics.median(a):g}"]
        for x, y in ((min(b), min(a)), (statistics.median(b), statistics.median(a))):
            pct = (y - x) * 100 / x if x else 0.0
            cells.append(f"{y - x:+g} ns ({pct:+.0f}%)")
        rows.append("| " + " | ".join(cells) + " |")
    return rows


def git(*args):
    return subprocess.run(["git", "-C", ROOT, *args], check=True, capture_output=True, text=True).stdout


def take_core(rev, to):
    """src/capabilities/core at `rev`, alone, into `to`/core."""
    shutil.rmtree(os.path.join(to, "core"), ignore_errors=True)
    tar = subprocess.run(["git", "-C", ROOT, "archive", rev, CORE], check=True, capture_output=True).stdout
    with tarfile.open(fileobj=io.BytesIO(tar)) as t:
        for m in t.getmembers():
            if m.isfile() and m.name.startswith(CORE + "/"):
                m.name = os.path.join("core", m.name[len(CORE) + 1 :])
                t.extract(m, to, filter="data")


def build(name, rev):
    """cap_cost.rs over the core at `rev`, built in OUT/`name`. The lints of
    the core files it mounts but does not call are held back unless the
    build fails."""
    to = os.path.join(OUT, name)
    os.makedirs(to, exist_ok=True)
    take_core(rev, to)
    shutil.copy2(os.path.join(HERE, "cap_cost.rs"), to)
    out = os.path.join(to, "cap_cost")
    cmd = ["rustc", "--edition", "2021", "-C", "opt-level=3", "-C", "codegen-units=1",
           "--check-cfg", "cfg(cap_cost_before)", "-o", out, os.path.join(to, "cap_cost.rs")]
    if name == "before":
        cmd[1:1] = ["--cfg", "cap_cost_before"]
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode != 0:
        sys.stderr.write(r.stderr)
        raise SystemExit(f"cap_cost did not build over the core at {rev}")
    return out


def machine():
    cpu = "unknown CPU"
    try:
        with open("/proc/cpuinfo") as f:
            cpu = next(l.split(":", 1)[1].strip() for l in f if l.startswith("model name"))
    except (OSError, StopIteration):
        pass
    rustc = subprocess.run(["rustc", "-V"], capture_output=True, text=True).stdout.strip()
    return f"{cpu}, {os.cpu_count()} CPUs, {platform.system()} {platform.release()}, {rustc}"


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--before", default=BEFORE)
    ap.add_argument("--after", default="HEAD")
    ap.add_argument("--runs", type=int, default=31)
    ap.add_argument("--no-pin", action="store_true")
    a = ap.parse_args()
    bins = {"before": build("before", a.before), "after": build("after", a.after)}
    pin = [] if a.no_pin or not shutil.which("taskset") else ["taskset", "-c", "0"]
    runs = {"before": {}, "after": {}}
    for _ in range(a.runs):
        for b in ("before", "after"):
            out = subprocess.run(pin + [bins[b]], check=True, capture_output=True, text=True).stdout
            for case, p50 in parse(out, b).items():
                runs[b].setdefault(case, []).append(p50)
    print(f"Machine: {machine()}{', pinned to CPU 0' if pin else ''}")
    print(f"Before: {git('rev-parse', '--short', a.before).strip()}, after: {git('rev-parse', '--short', a.after).strip()}")
    print(f"Runs: {a.runs} of each, alternating; each run is 31 repeats of 100 000 rounds per case")
    print("Core changed between them:")
    print(git("diff", "--stat", a.before, a.after, "--", CORE).rstrip() or " nothing")
    print()
    print("\n".join(table(runs["before"], runs["after"])))
    return 0


if __name__ == "__main__":
    sys.exit(main())
