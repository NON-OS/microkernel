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
CONFINED = ",disable-legacy=on,iommu_platform=on"

CELL_FLAGS = {"trap-stack-overflow": ["-smp", "4"], "proof-timer-fiq": ["-smp", "4"],
              # QEMU takes the last -cpu it is given.
              "proof-sme-nofa64": ["-cpu", "max,sme_fa64=off"]}


def with_gic(flags, version):
    """`flags` with the virt GIC set to `version` (2 or 3) wherever it is
    named. The kernel drives either, from the device tree; the hardware
    matrix boots the core cell on both."""
    return [f.replace("gic-version=3", f"gic-version={version}") if f.startswith("virt,") else f
            for f in flags]


# The cells that boot past the IOMMU posture: the kernel stops a boot whose
# bus masters no IOMMU confines (src/memory/iommu/no_iommu_stop.rs), so each
# needs the machine with an SMMUv3 in front of every device.
CONFINED_CELLS = ("core", "proof-timer-fiq", "proof-sme", "proof-sme-nofa64", "trap-thread-stack")


def direct_flags(cell):
    """Select the DMA-confined machine for the cells that boot past the
    IOMMU posture."""
    flags = QEMU_FLAGS
    if cell in CONFINED_CELLS:
        confined = {
            "virt,gic-version=3": "virt,gic-version=3,iommu=smmuv3",
            "virtio-rng-pci": "virtio-rng-pci" + CONFINED,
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

# A virtio device behind the SMMU: the kernel confines every bus master to
# a domain and stops a boot with DMA it cannot confine
# (src/memory/iommu/no_iommu_stop.rs).
def confined_machine():
    """virt as nonos-qemu --arch aarch64 boots it: the device tree from the
    firmware (acpi=off), an SMMUv3 in front of the RNG, no network card. The
    loader starts nothing on less memory than the image needs
    (nonos-bootloader/src/loader/room/need.rs), so the machine has 2 GiB."""
    machine = {"virt,gic-version=3": "virt,gic-version=3,acpi=off,iommu=smmuv3",
               "512": "2048", "virtio-rng-pci": "virtio-rng-pci" + CONFINED}
    return [machine.get(f, f) for f in QEMU_FLAGS] + ["-smp", "4", "-nic", "none"]


def esp_disk(esp):
    """The ESP directory as a virtio disk behind the SMMU."""
    return ["-drive", f"if=none,id=esp,format=raw,file=fat:rw:{esp}",
            "-device", "virtio-blk-pci,drive=esp" + CONFINED]


def esp_args(esp, firmware, varstore):
    """edk2 booting the ESP on the confined machine (tools/nonos_qemu/arm.py).
    The variable store is a copy, and leaves the firmware file intact."""
    vars_copy = Path(tempfile.mkdtemp()) / "vars.fd"
    vars_copy.write_bytes(Path(varstore).read_bytes())
    return confined_machine() + [
        "-drive", f"if=pflash,format=raw,readonly=on,file={firmware}",
        "-drive", f"if=pflash,format=raw,file={vars_copy}"] + esp_disk(esp)


def uboot_args(esp, uboot):
    """The U-Boot qemu_arm64 build as the firmware, on the machine esp_args
    boots, finding the ESP on its virtio disk as its distro boot does, with
    no variable store: U-Boot keeps none on virt."""
    return confined_machine() + ["-bios", str(uboot)] + esp_disk(esp)
