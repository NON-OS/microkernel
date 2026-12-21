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
        'python3 benchmarks/sel4/run.py --pins PINS [--reps 5] [--jobs 8] [--build-only]'"""

import argparse
import importlib.util
import os
import shutil
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(ROOT, "tools"))

from nonos_qemu import machine  # noqa: E402

sys.path.insert(0, HERE)
import parse  # noqa: E402

OUT = os.path.join(ROOT, "target", "sel4")
APPS_OFF = ("IRQUSER", "SCHED", "SIGNAL", "MAPPING", "SYNC", "FAULT", "SMP", "VCPU")
MEM, SMP, TIMEOUT = "4G", 4, 900
DONE = "All is well in the universe"


# What the x86_64 build ran with on 2026-12-21: host programs, and the
# Python modules the seL4 build scripts import.
TOOLS = ("cmake", "ninja", "gcc", "xmllint", "protoc", "cpio")
MODULES = ("jinja2", "ply", "elftools", "lxml", "six", "yaml", "jsonschema",
           "libarchive", "google.protobuf")


def missing():
    """The tools and modules the build needs that this machine lacks."""
    tools = [t for t in TOOLS if shutil.which(t) is None]
    mods = []
    for m in MODULES:
        try:
            if importlib.util.find_spec(m) is None:
                mods.append(m)
        except ModuleNotFoundError:
            mods.append(m)
    return tools + [f"python3 module {m}" for m in mods]


def build(pins, out, jobs):
    """The kernel and the sel4bench image, built into OUT/build; the build
    prints to OUT/build.log."""
    b = os.path.join(out, "build")
    shutil.rmtree(b, ignore_errors=True)
    os.makedirs(b)
    flags = ["-DPLATFORM=x86_64", "-DRELEASE=TRUE", "-DFASTPATH=TRUE", "-DHARDWARE=ON", "-DIPC=ON",
             *(f"-D{a}=OFF" for a in APPS_OFF)]
    with open(os.path.join(out, "build.log"), "w") as log:
        for argv in ([os.path.join(pins, "init-build.sh"), *flags], ["ninja", "-j", str(jobs)]):
            subprocess.run(argv, cwd=b, check=True, stdout=log, stderr=subprocess.STDOUT)
    images = os.path.join(b, "images")
    kernel = [f for f in os.listdir(images) if f.startswith("kernel-")]
    app = [f for f in os.listdir(images) if f.startswith("sel4bench")]
    if len(kernel) != 1 or len(app) != 1:
        raise RuntimeError(f"images: expected one kernel and one sel4bench image, found {os.listdir(images)}")
    return os.path.join(images, kernel[0]), os.path.join(images, app[0])


def boot(qemu, kernel, app, serial):
    """One boot to sel4bench's last line, or the timeout."""
    argv = [qemu, "-machine", "q35", "-m", MEM, "-smp", str(SMP), *machine.accel(),
            "-kernel", kernel, "-initrd", app, "-display", "none", "-serial", f"file:{serial}", "-no-reboot"]
    p = subprocess.Popen(argv, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    end = time.monotonic() + TIMEOUT
    try:
        while time.monotonic() < end and p.poll() is None:
            time.sleep(2)
            if os.path.exists(serial) and DONE in open(serial, errors="replace").read():
                return True
        return False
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
    a = ap.parse_args()
    out = os.path.abspath(a.out)
    os.makedirs(out, exist_ok=True)
    lack = missing()
    if lack:
        print(f"sel4: this machine lacks {', '.join(lack)}; the build may stop on it", flush=True)
    kernel, app = build(os.path.abspath(a.pins), out, a.jobs)
    print(f"sel4: built {os.path.basename(kernel)} and {os.path.basename(app)}")
    if a.build_only:
        return
    if not os.access("/dev/kvm", os.R_OK | os.W_OK):
        sys.exit("sel4: no writable /dev/kvm; figures under emulation are not kept")
    boots = []
    for i in range(a.reps):
        log = os.path.join(out, f"sel4-{i}.log")
        ok = boot(a.qemu, kernel, app, log)
        print(f"sel4: boot {i} {'done' if ok else 'did not finish'}", flush=True)
        boots.append(parse.results(open(log, errors="replace").read()) if os.path.exists(log) else {})
    head = (f"- date: {time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())}\n"
            f"- sel4bench-manifest: 17.0.0\n- qemu: {a.qemu}\n- boots: {a.reps}\n")
    with open(os.path.join(out, "summary.md"), "w") as f:
        f.write(f"# seL4 run\n\n{head}\n{parse.table(boots)}")
    print(head + "\n" + parse.table(boots))


if __name__ == "__main__":
    main()
