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
"""The seL4 side of CMP-KRN and rows O-K3 and O-K4: sel4bench built from
its pinned release for x86_64, release mode, fast path on, only the two
apps the rows read (`hardware`, whose null system call answers O-K3, and
`ipc`, whose call and reply answers O-K4), booted under KVM with the
QEMU, accelerator, CPU model, memory and CPUs of the NONOS and Linux
guests, its JSON results taken from the serial line.

    bash benchmarks/sel4/fetch_pins.sh PINS
    nix-shell benchmarks/sel4/shell.nix --run \
        'python3 benchmarks/sel4/run.py --pins PINS [--reps 5] [--jobs 8] [--pcid auto] [--build-only]'"""

import argparse
import os
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))

from nonos_qemu import machine  # noqa: E402

sys.path.insert(0, HERE)
import image  # noqa: E402
import parse  # noqa: E402

OUT = os.path.join(ROOT, "target", "sel4")
MEM, SMP, TIMEOUT = "4G", 4, 900
DONE = "All is well in the universe"


def boot(qemu, kernel, app, serial):
    """One boot to sel4bench's last line, a line that says the kernel
    stopped, or the timeout; why it ended, as one line of text."""
    argv = [qemu, "-machine", "q35", "-m", MEM, "-smp", str(SMP), *machine.accel(),
            "-kernel", kernel, "-initrd", app, "-display", "none", "-serial", f"file:{serial}", "-no-reboot"]
    p = subprocess.Popen(argv, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    end = time.monotonic() + TIMEOUT
    try:
        while time.monotonic() < end and p.poll() is None:
            time.sleep(2)
            text = ""
            if os.path.exists(serial):
                with open(serial, errors="replace") as f:
                    text = f.read()
            if DONE in text:
                return "done"
            if stop := parse.stopped(text):
                return f"stopped: {stop}"
        return "exited" if p.poll() is not None else f"did not finish in {TIMEOUT} s"
    finally:
        p.kill()
        p.wait()


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--pins", required=True)
    ap.add_argument("--reps", type=int, default=5)
    ap.add_argument("--build-only", action="store_true")
    ap.add_argument("--jobs", type=int, default=8, help="build jobs at once")
    ap.add_argument("--qemu", default="qemu-system-x86_64")
    ap.add_argument("--out", default=OUT)
    ap.add_argument("--pcid", choices=("auto", "on", "off"), default="auto",
                    help="seL4 PCID support; auto follows this processor")
    a = ap.parse_args()
    out = os.path.abspath(a.out)
    os.makedirs(out, exist_ok=True)
    lack = image.missing()
    if lack:
        print(f"sel4: this machine lacks {', '.join(lack)}; the build may stop on it", flush=True)
    with open("/proc/cpuinfo") as f:
        pcid = image.pcid_flag(f.read()) if a.pcid == "auto" else a.pcid == "on"
    kernel, app = image.build(os.path.abspath(a.pins), out, a.jobs, pcid)
    print(f"sel4: built {os.path.basename(kernel)} and {os.path.basename(app)}")
    if a.build_only:
        return
    if not os.access("/dev/kvm", os.R_OK | os.W_OK):
        sys.exit("sel4: no writable /dev/kvm; figures under emulation are not kept")
    boots = []
    for i in range(a.reps):
        log = os.path.join(out, f"sel4-{i}.log")
        print(f"sel4: boot {i} {boot(a.qemu, kernel, app, log)}", flush=True)
        boots.append(parse.results(open(log, errors="replace").read()) if os.path.exists(log) else {})
    head = (f"- date: {time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())}\n"
            f"- sel4bench-manifest: 17.0.0\n- qemu: {a.qemu}\n- boots: {a.reps}\n"
            f"- KernelSupportPCID: {'ON' if pcid else 'OFF'}"
            f"{' (this processor has no PCID)' if a.pcid == 'auto' and not pcid else ''}\n")
    with open(os.path.join(out, "summary.md"), "w") as f:
        f.write(f"# seL4 run\n\n{head}\n{parse.table(boots)}")
    print(head + "\n" + parse.table(boots))


if __name__ == "__main__":
    main()
