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
"""The City and the desktop on the small machine, on the host: one core and
a 256 MiB profile. Builds and runs, each pinned to one core and under an
address-space limit of 256 MiB, the timing the proofs already keep:

  userland/city_proofs/examples/busy_view.rs  the City at its busiest view,
      each look at 1920x1080 and 3840x2160: its frame drawn and graded,
      median and 90th percentile, and the most heap it held;
  userland/desktop_screen_proofs/examples/repaint.rs  the desktop's chrome
      painted again after a menu click, at 1920x1080, 2560x1440 and
      3840x2160: mean and 99th percentile.

and says, beside each program's lines, its peak resident memory and whether
it ran within the limit. One line each, in this form:

    SMALL-MACHINE: city Model city 3840x2160 median_ms=36.10 p90_ms=40.22 heap_mib=7.9
    SMALL-MACHINE: desktop 3840x2160 mean_ms=1.20 p99_ms=1.43
    SMALL-MACHINE: city peak_rss_mib=118.4 cap_mib=256 PASS

    python3 benchmarks/city/small_machine.py [--core N] [--cap-mib 256] [--target-dir DIR]

It is the host: no compositor copy, no display wait, no kernel. A booted run
on a one-core, 256 MiB machine is benchmarks/city/one_core.py."""

import argparse
import os
import re
import resource
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
RUNS = (
    ("city", "userland/city_proofs", "busy_view"),
    ("desktop", "userland/desktop_screen_proofs", "repaint"),
)
CITY = re.compile(r"^(?P<look>.+) (?P<size>\d+x\d+): median (?P<med>[\d.]+) ms, 90th (?P<p90>[\d.]+) ms, heap peak (?P<heap>[\d.]+) MiB")
DESK = re.compile(r"^chrome after a menu click at (?P<size>\d+x\d+), scale \d+ quarters: mean (?P<mean>[\d.]+) ms, p99 (?P<p99>[\d.]+) ms")


def lines(name, out):
    """The SMALL-MACHINE lines of a run's output: one for each frame line it
    printed, in the order printed."""
    said = []
    for line in out.splitlines():
        m = CITY.match(line) if name == "city" else DESK.match(line)
        if not m:
            continue
        if name == "city":
            said.append(f"SMALL-MACHINE: city {m['look']} {m['size']} median_ms={m['med']} p90_ms={m['p90']} heap_mib={m['heap']}")
        else:
            said.append(f"SMALL-MACHINE: desktop {m['size']} mean_ms={m['mean']} p99_ms={m['p99']}")
    return said


def verdict(name, rc, peak_kib, cap_mib):
    """The line on a run's memory: its peak resident set, and PASS only when
    it ran to its end within the limit."""
    peak = peak_kib / 1024
    ok = rc == 0 and peak <= cap_mib
    return f"SMALL-MACHINE: {name} peak_rss_mib={peak:.1f} cap_mib={cap_mib} {'PASS' if ok else 'FAIL'}"


def run(binary, core, cap_mib):
    """Runs `binary` pinned to `core` under a `cap_mib` address-space limit:
    (exit status, stdout, peak resident set in KiB)."""
    cap = cap_mib << 20

    def small():
        os.sched_setaffinity(0, {core})
        resource.setrlimit(resource.RLIMIT_AS, (cap, cap))

    p = subprocess.Popen([str(binary)], stdout=subprocess.PIPE, text=True, preexec_fn=small)
    out = p.stdout.read()
    p.stdout.close()
    # Its own resources, not those of every child this script reaped.
    _, status, usage = os.wait4(p.pid, 0)
    p.returncode = os.waitstatus_to_exitcode(status)
    return p.returncode, out, usage.ru_maxrss


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--core", type=int, default=0)
    ap.add_argument("--cap-mib", type=int, default=256)
    ap.add_argument("--target-dir", default=str(ROOT / "target" / "small-machine"))
    a = ap.parse_args(argv)
    failed = False
    for name, crate, example in RUNS:
        build = ["cargo", "build", "-q", "--release", "--example", example, "--target-dir", a.target_dir]
        if subprocess.run(build, cwd=ROOT / crate).returncode:
            print(f"SMALL-MACHINE: {name} FAIL the {example} example did not build")
            failed = True
            continue
        rc, out, peak = run(Path(a.target_dir) / "release" / "examples" / example, a.core, a.cap_mib)
        for line in lines(name, out):
            print(line, flush=True)
        said = verdict(name, rc, peak, a.cap_mib)
        print(said, flush=True)
        failed |= said.endswith("FAIL")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
