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
"""The probes and statistics of the kernel latency rows O-K3 to O-K5, run
by this harness: ../os-latency/linux_lat.c built as its own run_linux.sh
builds it, its three probes run with the samples and CPUs its method sets,
and its own reduce.py over the lines. Nothing of os-latency is copied, so
the rows and CMP-KRN read one probe and one statistic: fenced counter,
the floor of empty counter pairs subtracted, nearest-rank p50 and p99,
the median across runs and the worst p99."""

import importlib.util
import os
import subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
OS_LATENCY = os.path.normpath(os.path.join(HERE, "..", "os-latency"))

# Probe, samples per run, as the os-latency method sets them; the guest
# runs the same list (src/guest_oslat.rs), held equal by test_oslat.py.
PROBES = (("syscall", 1_000_000), ("pipe", 100_000), ("switch", 100_000))
# The probe on CPU 2 and its peer on CPU 3, as the method pins them.
CPU, PEER = 2, 3


def build(out, static):
    """Compile linux_lat.c into `out`, with the flags of run_linux.sh, and
    static when asked; the path of the program."""
    prog = os.path.join(out, "linux_lat-static" if static else "linux_lat")
    flags = ["-static"] if static else []
    subprocess.run(["cc", "-O2", "-Wall", "-Wextra", "-Werror", "-pthread", *flags, "-o", prog,
                    os.path.join(OS_LATENCY, "linux_lat.c")], check=True, capture_output=True)
    return prog


def run_probes(prog, log):
    """Each probe once, its line appended to the open file `log`."""
    for probe, n in PROBES:
        r = subprocess.run([prog, probe, str(n), str(CPU), str(PEER)], capture_output=True, text=True)
        log.write(r.stdout if r.returncode == 0 else f"LINUX oslat {probe}: FAIL exit {r.returncode}\n")
        log.flush()


def _reduce_module():
    spec = importlib.util.spec_from_file_location("os_latency_reduce", os.path.join(OS_LATENCY, "reduce.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def table(logs):
    """The O-K table, in cycles, for `logs`, each a (system label, text of
    one run), reduced by os-latency/reduce.py one system at a time."""
    reduce = _reduce_module()
    by_system = {}
    for label, text in logs:
        by_system.setdefault(label, []).extend(text.splitlines())
    out = ["| System | Row | Probe | Runs | p50 cycles, median | p99 cycles, median | p99 cycles, worst |",
           "|---|---|---|---|---|---|---|"]
    for label, lines in by_system.items():
        for e in reduce.reduce(reduce.parse(lines)):
            for kernel in ("nonos", "linux"):
                k = e[kernel]
                if k["runs"]:
                    out.append(f"| {label} | {e['row']} | {k['probe']} | {k['runs']} | "
                               f"{k['p50_cycles']} | {k['p99_cycles']} | {k['worst_p99_cycles']} |")
    return "\n".join(out) + "\n"
