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
"""The boot aggregate: one proof over the first N capsule manifests of the trust
set, proved and checked as the kernel checks it (nonos-stark-enroll
aggregate-bench), at each thread count. Runs are interleaved across the thread
counts so drift in the machine falls on all of them alike. The median and p95
(nearest rank) of each are printed, and the blob hashes of every run must agree:
the proof may not depend on how many threads made it."""

import math
import os
import subprocess

from .capsules import built_tool
from .host import ROOT

TRUST = ROOT / "nonos-data" / "trust"


def quantiles(xs):
    """Median and p95 by nearest rank, of a non-empty list."""
    s = sorted(xs)
    mid = len(s) // 2
    median = s[mid] if len(s) % 2 else (s[mid - 1] + s[mid]) / 2
    return median, s[max(math.ceil(0.95 * len(s)) - 1, 0)]


def once(tool, threads, count):
    """One run at `threads` threads: (prove_us, verify_us, bytes, blob), or None."""
    env = dict(os.environ, RAYON_NUM_THREADS=str(threads))
    r = subprocess.run([str(tool), "aggregate-bench", str(TRUST), str(count)], env=env,
                       capture_output=True, text=True)
    line = next((ln for ln in r.stdout.splitlines() if ln.startswith("aggregate:")), "")
    f = dict(kv.split("=", 1) for kv in line.split()[1:])
    if r.returncode != 0 or not f:
        return None
    return int(f["prove_us"]), int(f["verify_us"]), int(f["bytes"]), f["blob"]


def run(threads, reps, count, tool=None):
    """Print one line per thread count; True when every run passed and agreed."""
    tool = tool or built_tool()
    got = {t: [] for t in threads}
    for _ in range(reps):
        for t in threads:
            r = once(tool, t, count)
            if r is None:
                print(f"aggregate, {t} threads: a run failed")
                return False
            got[t].append(r)
    blobs = {r[3] for rs in got.values() for r in rs}
    for t, rs in got.items():
        pm, pp = quantiles([r[0] / 1e3 for r in rs])
        vm, vp = quantiles([r[1] / 1e3 for r in rs])
        print(f"aggregate, {t} threads, {count or 'all'} manifests, {len(rs)} runs: "
              f"prove median {pm:.0f} ms p95 {pp:.0f} ms, "
              f"check median {vm:.1f} ms p95 {vp:.1f} ms, {rs[0][2]} bytes")
    same = len(blobs) == 1
    print(f"aggregate: blob {'identical' if same else 'DIFFERS'} across thread counts "
          f"({', '.join(sorted(blobs))})")
    return same
