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
"""Build the high-memory boot images and argument lists."""

from arm64_image import image
from pathlib import Path
import subprocess
import tempfile
from .qemu_args import CONFINED
from .machine_checks import (
    HIGH_DTB, HIGH_KERNEL, HIGH_MEM_REG, HIGH_RAM_MIB, TERA_DTB, TERA_KERNEL, TERA_MEM_REG, TERA_QEMU_GIB,
    TERA_VIRT_MEM_REG, VIRT_MEM_REG,
)


def mov64(rd, value, op=0xD2800000):
    """MOVZ then MOVK for each 16 bits of `value` into x`rd`."""
    words = []
    for hw in range(4):
        words.append(op | hw << 21 | ((value >> (16 * hw)) & 0xFFFF) << 5 | rd)
        op = 0xF2800000
    return words


def m1n1_stub(dtb, entry):
    """x0 = dtb, x1-x3 = 0, branch to entry: the state of the arm64 boot protocol,
    at EL2 with the MMU off, as the QEMU reset leaves it for -bios."""
    orr_zero = [0xAA1F03E0 | rd for rd in (1, 2, 3)]
    words = mov64(0, dtb) + orr_zero + mov64(4, entry) + [0xD61F0080]
    return b"".join(w.to_bytes(4, "little") for w in words)


# Both cells boot past the IOMMU posture, so their machine has an SMMUv3 in
# front of the RNG and no network card, as the confined core machine has;
# the tree QEMU dumps then names the SMMU, and the rewrite keeps it.
HIGH_MACHINE = "virt,gic-version=3,virtualization=on,iommu=smmuv3"
TERA_MACHINE = HIGH_MACHINE + ",highmem=on"
DEVICES = ["-device", "virtio-rng-pci" + CONFINED, "-nic", "none"]


def high_args(qemu, elf):
    """The Image at HIGH_KERNEL with a tree that has no RAM below 4 GiB."""
    img = image(elf)
    tmp = Path(tempfile.mkdtemp())
    machine = HIGH_MACHINE
    stock = tmp / "virt.dtb"
    subprocess.run([qemu, "-M", f"{machine},dumpdtb={stock}", "-cpu", "max", "-smp", "4",
                    "-m", str(HIGH_RAM_MIB), "-nographic", *DEVICES],
                   check=True, capture_output=True)
    tree = stock.read_bytes()
    if tree.count(VIRT_MEM_REG) != 1:
        raise ValueError("virt's tree does not have exactly one memory reg of the expected shape")
    (tmp / "high.dtb").write_bytes(tree.replace(VIRT_MEM_REG, HIGH_MEM_REG))
    (tmp / "kernel.img").write_bytes(img)
    (tmp / "stub.bin").write_bytes(m1n1_stub(HIGH_DTB, HIGH_KERNEL))
    return ["-M", machine, "-cpu", "max", "-smp", "4", "-m", str(HIGH_RAM_MIB), "-nographic",
            "-serial", "mon:stdio", *DEVICES, "-bios", str(tmp / "stub.bin"),
            "-device", f"loader,file={tmp / 'high.dtb'},addr={HIGH_DTB:#x},force-raw=on",
            "-device", f"loader,file={tmp / 'kernel.img'},addr={HIGH_KERNEL:#x},force-raw=on"]


def tera_args(qemu, elf):
    """The Image at TERA_KERNEL with a tree that has RAM only from 1 TiB."""
    img = image(elf)
    tmp = Path(tempfile.mkdtemp())
    machine = TERA_MACHINE
    size = f"{TERA_QEMU_GIB}G"
    backing = tmp / "ram.img"
    with open(backing, "wb") as f:
        f.truncate(TERA_QEMU_GIB << 30)
    ram = ["-m", size, "-object", f"memory-backend-file,id=ram,size={size},mem-path={backing},share=on",
           "-machine", "memory-backend=ram"]
    stock = tmp / "virt.dtb"
    subprocess.run([qemu, "-M", f"{machine},dumpdtb={stock}", "-cpu", "max", "-smp", "4", *ram,
                    "-nographic", *DEVICES], check=True, capture_output=True)
    tree = stock.read_bytes()
    if tree.count(TERA_VIRT_MEM_REG) != 1:
        raise ValueError("virt's tree does not have exactly one memory reg of the expected shape")
    (tmp / "tera.dtb").write_bytes(tree.replace(TERA_VIRT_MEM_REG, TERA_MEM_REG))
    (tmp / "kernel.img").write_bytes(img)
    (tmp / "stub.bin").write_bytes(m1n1_stub(TERA_DTB, TERA_KERNEL))
    return ["-M", machine, "-cpu", "max", "-smp", "4", *ram, "-nographic",
            "-serial", "mon:stdio", *DEVICES, "-bios", str(tmp / "stub.bin"),
            "-device", f"loader,file={tmp / 'tera.dtb'},addr={TERA_DTB:#x},force-raw=on",
            "-device", f"loader,file={tmp / 'kernel.img'},addr={TERA_KERNEL:#x},force-raw=on"]
