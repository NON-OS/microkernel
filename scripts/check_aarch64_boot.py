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
"""Run ARM boot checks and print the verdict."""

import argparse
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from check_kernel_elf import Elf  # noqa: E402
from aarch64_boot_checks import cell_help  # noqa: E402
from aarch64_boot_checks.apple_interrupt_args import aic_args  # noqa: E402
from aarch64_boot_checks.cells import CELLS  # noqa: E402
from aarch64_boot_checks.core import trap_lines  # noqa: E402
from aarch64_boot_checks.desktop_checks import SETTLE_SECS, desktop_args, picture  # noqa: E402
from aarch64_boot_checks.high_memory_args import high_args, mov64 as mov64, tera_args  # noqa: E402
from aarch64_boot_checks.qemu_args import esp_args, kernel_args, uboot_args, with_gic  # noqa: E402
from aarch64_boot_checks.selftest import self_test  # noqa: E402
from aarch64_boot_checks.serial import boot  # noqa: E402


def main():
    ap = argparse.ArgumentParser(description=cell_help.__doc__.splitlines()[0])
    ap.add_argument("--cell", choices=sorted(CELLS))
    ap.add_argument("--elf", type=Path, help="the kernel ELF whose Image is booted and ELR read against")
    ap.add_argument("--log", type=Path, help="where the serial log is written")
    ap.add_argument("--deadline", type=float, default=300.0, help="seconds before QEMU is stopped")
    ap.add_argument("--qemu", default="qemu-system-aarch64")
    ap.add_argument("--gic", type=int, choices=(2, 3), default=3,
                    help="virt's GIC version for the cells booted with -kernel (default 3)")
    ap.add_argument("--esp", type=Path, help="for the esp cell: the ESP directory edk2 boots")
    ap.add_argument("--firmware", help="for the esp cell: edk2's aarch64 code (AAVMF)")
    ap.add_argument("--vars", help="for the esp cell: edk2's aarch64 variable store (AAVMF_VARS)")
    ap.add_argument("--uboot", type=Path, help="for the uboot cell: U-Boot's qemu_arm64 u-boot.bin")
    ap.add_argument("--replay", type=Path, help="judge this saved log instead of booting")
    ap.add_argument("--self-test", action="store_true")
    a = ap.parse_args()
    if a.self_test:
        return self_test()
    if not a.cell or not a.elf:
        ap.error("--cell and --elf are required")
    elf = Elf(a.elf.read_bytes())
    screen, how = [], {}
    if a.replay:
        lines = a.replay.read_text(errors="replace").splitlines()
        note = f"replayed {a.replay}"
    else:
        if a.cell in ("esp", "esp-userspace", "esp-capsules"):
            if not (a.esp and a.firmware and a.vars):
                ap.error("the esp cells need --esp, --firmware and --vars")
            args = esp_args(a.esp, a.firmware, a.vars)
        elif a.cell in ("esp-desktop", "esp-tools"):
            if not (a.esp and a.firmware and a.vars):
                ap.error("the esp cells need --esp, --firmware and --vars")
            sock = Path(tempfile.mkdtemp()) / "qmp.sock"
            args = desktop_args(a.esp, a.firmware, a.vars, sock)
            shot = (a.log or sock).with_suffix(".ppm")
            how = {"settle": SETTLE_SECS, "at_end": lambda: screen.extend(picture(sock, shot))}
        elif a.cell == "tera-ram":
            args = tera_args(a.qemu, elf)
        elif a.cell == "uboot-userspace":
            if not (a.esp and a.uboot):
                ap.error("the uboot cell needs --esp and --uboot")
            args = uboot_args(a.esp, a.uboot)
        elif a.cell == "high-ram":
            args = high_args(a.qemu, elf)
        elif a.cell == "apple-aic":
            args = aic_args(a.qemu, elf)
        else:
            args = with_gic(kernel_args(elf, a.cell), a.gic)
        log = a.log or Path(tempfile.mkdtemp()) / f"{a.cell}.log"
        lines, elapsed, satisfied = boot(a.qemu, args, a.cell, a.deadline, log, **how)
        note = f"{len(lines)} lines in {elapsed:.0f}s, log {log}" + ("" if satisfied else ", deadline hit")
    failed = CELLS[a.cell][0](lines, elf) + screen
    if failed:
        print(f"aarch64-boot: cell {a.cell} FAILED ({note}):")
        for line in failed:
            print(f"  {line}")
        return 1
    print(f"aarch64-boot: cell {a.cell} passed ({note})")
    for line in trap_lines(lines):
        print(f"  {line}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
