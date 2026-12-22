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
"""The CMP-KRN latency run on one machine: the latency program on the host,
the same program as the init of a Linux KVM guest, and the NONOS booted
figures of userland/capsule_spawn_proof/latency.sh, each as many times as
asked. The guest has the QEMU, accelerator, CPU model, memory and CPUs the
NONOS boot has (pkgs.qemu, tools/nonos_qemu/machine.py, latency.sh), and
the Linux kernel of the nixpkgs the flake locks, so the boot that differs
is the kernel and nothing around it.

    python3 benchmarks/kernel-latency/run.py [--reps 5] [--only host,linux,nonos]

Every log, the machine and versions, and summary.md go to
target/kernel-latency/. A run with a guest stops without /dev/kvm, as
latency.sh does: a figure under emulation says nothing about either
kernel. The host run needs no KVM. Each run also takes the probes of the
O-K rows (oslat.py), so their table is in the same summary."""

import argparse
import os
import platform
import re
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))
sys.path.insert(0, HERE)

import bootlog  # noqa: E402
import failures  # noqa: E402
import oslat  # noqa: E402
import runs  # noqa: E402
from build import OUT, program, sh  # noqa: E402

def cpu_model():
    with open("/proc/cpuinfo") as f:
        return next((l.split(":", 1)[1].strip() for l in f if l.startswith("model name")), "?")


def tsc_rates(texts):
    """{fact: rate} per system: the median of the TSC rates its runs
    measured, the rate at which a figure in cycles becomes time."""
    rates = {}
    for label, text in texts:
        rates.setdefault(label, []).extend(int(m) for m in re.findall(r"^TSC hz=(\d+)$", text, re.M))
    return {f"tsc rate, {label}": f"{sorted(v)[len(v) // 2] / 1e9:.3f} GHz" for label, v in rates.items() if v}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--reps", type=int, default=5)
    ap.add_argument("--only", default="host,linux,nonos")
    a = ap.parse_args()
    guests = {"linux", "nonos"} & set(a.only.split(","))
    if guests and not os.access("/dev/kvm", os.R_OK | os.W_OK):
        sys.exit("run.py: no writable /dev/kvm; figures under emulation are not kept")
    os.makedirs(OUT, exist_ok=True)
    facts = {"commit": sh("git", "-C", ROOT, "rev-parse", "HEAD"),
             "date": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
             "cpu": cpu_model(), "host kernel": platform.release(), "reps": str(a.reps)}
    logs = []
    only = a.only.split(",")
    if "host" in only:
        runs.host_runs(a.reps, logs)
    if "linux" in only:
        runs.linux_runs(a.reps, logs, facts)
    if "nonos" in only:
        runs.nonos_runs(a.reps, logs, facts)
    pairs = [f"{label}={path}" for label, path, _ in logs]
    table = sh(program(static=False), "summarize", *pairs)
    texts, named = [], []
    for label, path, why in logs:
        with open(path, errors="replace") as f:
            text = f.read()
        texts.append((label, text))
        named.append((label, path, text, why))
    facts.update(tsc_rates(texts))
    # sh() strips the last newline the summary printed; put it back.
    table += "\n\n" + oslat.table(texts)
    table += "\n" + bootlog.section([(label, path, text) for label, path, text, _ in named])
    failed, n_failed = failures.section(named)
    table += "\n" + failed
    head = "".join(f"- {k}: {v}\n" for k, v in facts.items())
    with open(os.path.join(OUT, "summary.md"), "w") as f:
        f.write(f"# CMP-KRN latency run\n\n{head}\n{table}\n")
    print(head + "\n" + table)
    if n_failed:
        sys.exit(f"run.py: {n_failed} failures; see summary.md")


if __name__ == "__main__":
    main()
