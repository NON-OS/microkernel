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
"""The boot aggregate built for the least x86-64 (SSE2, no AVX, no SHA
extensions) and for every instruction this processor has. Each build proves the
whole trust set and the two blobs must be the same bytes; then each build checks
both blobs on one thread, --reps times, interleaved. The median and p95 of the
check and its peak resident memory, from wait4, are printed. Only the kernel's
check runs in those processes (nonos-stark-enroll aggregate-check), so the
memory is the verifier's together with the manifests it measures."""

import os
import subprocess
import tempfile
from pathlib import Path

from .aggregate import TRUST, quantiles
from .capsules import TOOL_DIR

CPUS = ("x86-64", "native")


def build(cpu):
    """The release enroll tool built with -C target-cpu=`cpu`, in its own target dir."""
    target = TOOL_DIR / "target" / f"cpu-{cpu}"
    env = dict(os.environ, RUSTFLAGS=f"-C target-cpu={cpu}", CARGO_TARGET_DIR=str(target))
    subprocess.run(["cargo", "build", "--release", "--quiet"], cwd=TOOL_DIR, env=env, check=True)
    return target / "release" / "nonos-stark-enroll"


def check(tool, out):
    """(verify_us, peak KiB) of one check on one thread, or None when it failed."""
    env = dict(os.environ, RAYON_NUM_THREADS="1")
    p = subprocess.Popen([str(tool), "aggregate-check", str(TRUST), str(out)], env=env,
                         stdout=subprocess.PIPE, text=True)
    text = p.stdout.read()
    p.stdout.close()
    _, status, usage = os.wait4(p.pid, 0)
    p.returncode = os.waitstatus_to_exitcode(status)
    line = next((ln for ln in text.splitlines() if ln.startswith("check:")), "")
    f = dict(kv.split("=", 1) for kv in line.split()[1:])
    if p.returncode != 0 or "verify_us" not in f:
        return None
    return int(f["verify_us"]), usage.ru_maxrss


def run(threads, reps):
    """Print the blobs' agreement and one line per build and blob; True when all held."""
    tools = {c: build(c) for c in CPUS}
    with tempfile.TemporaryDirectory() as d:
        outs = {c: Path(d) / c for c in CPUS}
        env = dict(os.environ, RAYON_NUM_THREADS=str(threads))
        for c in CPUS:
            subprocess.run([str(tools[c]), "aggregate", str(TRUST), str(outs[c])], env=env,
                           check=True, capture_output=True)
        blobs = {(outs[c] / "aggregate.bin").read_bytes() for c in CPUS}
        same = len(blobs) == 1
        print(f"isa: {' and '.join(CPUS)} prove the same blob: {'yes' if same else 'NO'}")
        got = {(c, b): [] for c in CPUS for b in CPUS}
        for _ in range(reps):
            for c, b in got:
                r = check(tools[c], outs[b])
                if r is None:
                    print(f"isa: {c} refused the {b} blob")
                    return False
                got[(c, b)].append(r)
        for (c, b), rs in got.items():
            med, p95 = quantiles([u for u, _ in rs])
            peak = max(k for _, k in rs) / 1024
            print(f"isa: {c} checks the {b} blob, 1 thread, {len(rs)} runs: "
                  f"median {med / 1000:.1f} ms p95 {p95 / 1000:.1f} ms, peak {peak:.1f} MiB")
    return same
