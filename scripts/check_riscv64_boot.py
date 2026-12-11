#!/usr/bin/env python3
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
"""Boot the riscv64 kernel under QEMU virt with OpenSBI and hold its serial log
to the core cell of the core path aarch64 holds: the markers in order, the VM
layer up with every kernel section mapped as declared, Core ready, and the
stop at the kernel check of the loader, which a kernel QEMU starts with no
loader never passes (C-50). No trap, panic or fatal line.

The default CPU has Zkr, the entropy source of the hart. Without it, and with no
TPM, the boot refuses by name ("[FATAL] entropy: ..."), as the entropy rule
requires (docs/hardware/failures.md HW-T1-001).

Usage: check_riscv64_boot.py --kernel <ELF> [--timeout SECONDS] [--log PATH] [--cpu MODEL]
Exit 0 when the log holds; otherwise print what is missing or forbidden.
"""
import argparse
import subprocess
import sys
import tempfile

MARKERS = [
    "[MEM] phys init OK",
    "[NONOS] Microkernel init",
    "[RNG] seeded from: cpu-entropy-instruction",
    "[VM] adopted root",
    "[KSEC] 4/4 sections mapped as declared",
    "[NONOS] device interrupt routing ready",
    "[NONOS] Core ready",
    "[BOOT-ATTEST] bootloader not checked: no boot-root record or trailer",
    "[ERROR] bootloader not admitted by the kernel's check; stopping",
]
FORBIDDEN = ["KERNEL FATAL TRAP", "[FATAL]", "panicked", "PANIC", "[UKERNEL] Entering userspace"]


def check(log: str) -> list[str]:
    bad, at = [], 0
    for m in MARKERS:
        found = log.find(m, at)
        if found < 0:
            bad.append(f"missing, or out of order: {m!r}")
        else:
            at = found + len(m)
    bad += [f"forbidden: {f!r}" for f in FORBIDDEN if f in log]
    return bad


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--kernel", required=True)
    ap.add_argument("--timeout", type=int, default=60)
    ap.add_argument("--log", help="keep the serial log here (default: a temporary file)")
    ap.add_argument("--cpu", default="rv64,zkr=true", help="QEMU -cpu model and options")
    a = ap.parse_args()
    with tempfile.NamedTemporaryFile(suffix=".log") as scratch:
        path = a.log or scratch.name
        cmd = ["qemu-system-riscv64", "-M", "virt", "-cpu", a.cpu, "-m", "512",
               "-display", "none", "-monitor", "none", "-serial", f"file:{path}",
               "-bios", "default", "-kernel", a.kernel]
        try:
            subprocess.run(cmd, timeout=a.timeout, check=False)
        except subprocess.TimeoutExpired:
            pass
        log = open(path, errors="replace").read()
    bad = check(log)
    for b in bad:
        print(f"check_riscv64_boot: {b}")
    print("check_riscv64_boot: " + ("FAIL" if bad else "the boot holds to the riscv64 core path"))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
