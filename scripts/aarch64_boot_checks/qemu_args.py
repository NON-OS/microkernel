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
"""Build QEMU arguments for direct kernel and firmware boot."""

from arm64_image import image, text_offset
from pathlib import Path
import tempfile


QEMU_FLAGS = ["-M", "virt,gic-version=3", "-cpu", "max", "-m", "512", "-nographic",
              "-serial", "mon:stdio", "-device", "virtio-rng-pci"]

# What a cell boots with beyond QEMU_FLAGS.
CELL_FLAGS = {"trap-stack-overflow": ["-smp", "4"], "proof-timer-fiq": ["-smp", "4"],
              # QEMU takes the last -cpu it is given.
              "proof-sme-nofa64": ["-cpu", "max,sme_fa64=off"]}


def with_gic(flags, version):
    """`flags` with the virt GIC set to `version` (2 or 3) wherever it is
    named. The kernel drives either, from the device tree; the hardware
    matrix boots the core cell on both."""
    return [f.replace("gic-version=3", f"gic-version={version}") if f.startswith("virt,") else f
            for f in flags]


def direct_flags(cell):
    """Select the DMA-confined machine for core, timer and SME cells."""
    flags = QEMU_FLAGS
    if cell in ("core", "proof-timer-fiq", "proof-sme", "proof-sme-nofa64"):
        confined = {
            "virt,gic-version=3": "virt,gic-version=3,iommu=smmuv3",
            "virtio-rng-pci": "virtio-rng-pci,disable-legacy=on,iommu_platform=on",
        }
        flags = [confined.get(arg, arg) for arg in flags] + ["-nic", "none"]
    return flags + CELL_FLAGS.get(cell, [])


def kernel_args(elf, cell):
    """Build direct boot arguments for the ELF image at its link address."""
    img = image(elf)
    if text_offset(img) != 0x8_0000:
        raise ValueError(f"text_offset {text_offset(img):#x}: ELR would not match the ELF")
    img_path = Path(tempfile.mkdtemp()) / "kernel.img"
    img_path.write_bytes(img)
    return direct_flags(cell) + ["-kernel", str(img_path)]

def esp_args(esp, firmware, varstore):
    """edk2 booting the ESP, with acpi=off so it publishes the device tree the
    loader needs. The variable store is a copy, and leaves the firmware file intact."""
    vars_copy = Path(tempfile.mkdtemp()) / "vars.fd"
    vars_copy.write_bytes(Path(varstore).read_bytes())
    flags = [f if f != "virt,gic-version=3" else "virt,gic-version=3,acpi=off" for f in QEMU_FLAGS]
    flags = [f if f != "512" else "1024" for f in flags]
    return flags + ["-smp", "4",
                    "-drive", f"if=pflash,format=raw,readonly=on,file={firmware}",
                    "-drive", f"if=pflash,format=raw,file={vars_copy}",
                    "-drive", f"format=raw,file=fat:rw:{esp}"]


def uboot_args(esp, uboot):
    """The U-Boot qemu_arm64 build as the firmware, finding the ESP on a
    virtio disk as its distro boot does, with no variable store: U-Boot keeps
    none on virt. The machine is the one esp_args boots."""
    flags = [f if f != "512" else "1024" for f in QEMU_FLAGS]
    return flags + ["-smp", "4", "-bios", str(uboot),
                    "-drive", f"if=none,id=esp,format=raw,file=fat:rw:{esp}",
                    "-device", "virtio-blk-pci,drive=esp"]
