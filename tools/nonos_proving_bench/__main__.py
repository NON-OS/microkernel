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
"""tools/nonos-proving-bench: the proofs NONOS makes, timed on this machine.

    tools/nonos-proving-bench [--starks DIR] [--only transfer|device|capsules|aggregate|isa]
                              [--threads 1,4] [--simd best,neon,scalar]
                              [--reps 5] [--slots 170] [--manifests 16]

transfer  stark8 proving one T1 transfer, in a STARKs checkout (--starks),
          at each thread count and SIMD level (NONOS_PROVER_SIMD; best is
          the fastest the processor has), the median of --reps runs.
device    one anonymous device proof and its check (nonos-device-attest).
capsules  N capsule slots cold, as a comparison; 170 is the x86_64 set.
aggregate the boot aggregate over the first --manifests manifests of the
          trust set (0 for all), proved and checked at each thread count,
          --reps runs each, interleaved; median and p95, and the blobs of
          every run compared byte for byte. A figure to record takes 20 runs.
isa       the whole trust set proved by a build for the least x86-64 and by
          one for this processor, the same bytes from both, and each check of
          either blob on one thread, --reps runs: time and peak memory.

Without --only, transfer and device run, and transfer only with --starks.
Exit 0 when every run proves and verifies, else 1."""

import argparse
import sys
from pathlib import Path

from . import aggregate, capsules, device, isa, transfer
from .host import machine


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--starks", type=Path, help="a NON-OS/STARKs checkout, for transfer")
    ap.add_argument("--only", choices=["transfer", "device", "capsules", "aggregate", "isa"])
    ap.add_argument("--threads", default="1,4", help="thread counts, comma-separated")
    ap.add_argument("--simd", default="best", help="transfer SIMD levels: best, neon, scalar")
    ap.add_argument("--reps", type=int, default=1, help="transfer runs per level, interleaved")
    ap.add_argument("--slots", type=int, default=170, help="capsule slots for capsules")
    ap.add_argument("--manifests", type=int, default=16, help="manifests for aggregate, 0 all")
    a = ap.parse_args()
    threads = [int(t) for t in a.threads.split(",") if t]
    modes = [a.only] if a.only else ["transfer", "device"]
    if "transfer" in modes and not a.starks:
        if a.only:
            sys.exit("nonos-proving-bench: transfer needs --starks DIR")
        modes.remove("transfer")
    print(f"machine: {machine()}")
    ok = True
    for m in modes:
        if m == "transfer":
            levels = [lv for lv in a.simd.split(",") if lv]
            ok &= transfer.run(a.starks.resolve(), threads, levels, max(a.reps, 1))
        elif m == "device":
            ok &= device.run(threads)
        elif m == "aggregate":
            ok &= aggregate.run(threads, max(a.reps, 1), max(a.manifests, 0))
        elif m == "isa":
            ok &= isa.run(max(threads), max(a.reps, 1))
        else:
            ok &= capsules.run(max(a.slots, 1))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
