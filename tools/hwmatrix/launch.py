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

"""The boot of a row, through tools/nonos-qemu: the launcher every other boot of
the image goes through, so a row differs from `make selftest` capsule boot
only on its own axis. The axis goes in as the options of the launcher, or as
NONOS_QEMU_EXTRA words where it has none (the CPU model, the SATA disk, the
Secure Boot flash)."""

import os
import re
import shlex

LAUNCHER = "tools/nonos-qemu"
FIRMWARE_DIR = "/usr/share/OVMF"
# Code, then the variable store it starts from.
FIRMWARE = {
    "ovmf": ("OVMF_CODE_4M.fd", "OVMF_VARS_4M.fd"),
    "ovmf-secboot-ms": ("OVMF_CODE_4M.secboot.fd", "OVMF_VARS_4M.ms.fd"),
}
# The end of the selftest: the attack capsule faults last, on purpose.
UNTIL = r"\[ATTACK-FAULT\]"


def firmware_paths(name, root=None):
    """(code, vars) for a firmware name, under OVMF_DIR or the place of the distribution."""
    base = root or os.environ.get("HWMATRIX_OVMF_DIR", FIRMWARE_DIR)
    code, store = FIRMWARE[name]
    return os.path.join(base, code), os.path.join(base, store)


def extra_words(row, sata_disk, ram_file=None):
    """The words NONOS_QEMU_EXTRA carries for `row`. With `ram_file`, the
    the memory of the guest is that file, sparse and shared, so the page of the host cache
    can write it back to disk (feasible.backing)."""
    words = []
    if ram_file:
        words += ["-object", f"memory-backend-file,id=hwm-ram,size={row.mem_gb}G,mem-path={ram_file},share=on",
                  "-machine", "memory-backend=hwm-ram"]
    if row.cpu:
        # QEMU keeps the last -cpu it is given: this one, after those of the launcher.
        words += ["-cpu", row.cpu]
    if row.firmware == "ovmf-secboot-ms":
        # The Secure Boot build keeps its variables behind SMM.
        words += ["-global", "driver=cfi.pflash01,property=secure,value=on"]
    if row.sata:
        # ide.0 is the port of the boot stick, from the launcher -drive.
        words += ["-drive", f"file={sata_disk},if=none,id=hwm-sata,format=raw",
                  "-device", "ide-hd,bus=ide.1,drive=hwm-sata"]
    return words


def argv(row, image, serial, timeout, python="python3"):
    args = [python, LAUNCHER, "--image", image, "--fresh", "--headless", "--net", "isolated",
            "--smp", str(row.smp), "--mem", f"{row.mem_gb}G", "--serial", serial,
            "--timeout", str(timeout)]
    # An image without the attack suite runs until its own lines instead.
    if row.attack:
        args += ["--expect", UNTIL]
    # The device lines too: some (USB enumeration under TCG) come after the
    # attack suite end, and the boot must run until they do.
    for line in row.expect:
        args += ["--expect", re.escape(line)]
    if row.tpm:
        args.append("--tpm")
    if row.nvme:
        args.append("--install-target")
    if row.usb_data:
        args.append("--usb-data")
    if row.stick_usb:
        args += ["--stick", "--usb"]
    for lane in row.lanes:
        args += ["--lane", lane]
    return args


def environment(row, sata_disk, base=None, ram_file=None):
    env = dict(os.environ if base is None else base)
    env["OVMF"], env["OVMF_VARS"] = firmware_paths(row.firmware)
    env["NONOS_QEMU_EXTRA"] = shlex.join(extra_words(row, sata_disk, ram_file))
    return env


def qemu_line(stdout):
    """The QEMU command the launcher printed before it started QEMU."""
    for line in stdout.splitlines():
        if line.startswith("qemu-system-"):
            return line
    return ""
