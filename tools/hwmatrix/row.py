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

"""One row of the emulated matrix: a QEMU configuration that differs from
the baseline on one axis, and the lines its boot must show."""

from dataclasses import dataclass, field, replace

ARCHES = ("x86_64", "aarch64", "riscv64")
FIRMWARE = ("ovmf", "ovmf-secboot-ms", "direct", "opensbi")
AXES = ("baseline", "cpu", "firmware", "device", "memory", "smp", "arch")
# The kernel features each image adds to the selftest profile, passed to
# tools/nonos-dev-image --with-feature.
IMAGE_FEATURES = {
    "aarch64-core": (),
    "riscv64-core": (),
    "selftest": (),
    "selftest-nic": ("microkernel-driver-e1000", "microkernel-driver-e1000e", "microkernel-driver-rtl8139"),
    # The development twin of the qemu profile, the desktop image: its store lives
    # on its disk, so a row can see it served over USB. No attack suite.
    "desktop": (),
}
# The images that carry the attack suite, whose end a boot runs to and whose
# checker judges the selftest.
ATTACK_IMAGES = ("selftest", "selftest-nic")


@dataclass(frozen=True)
class Row:
    name: str
    axis: str
    arch: str = "x86_64"
    machine: str = "q35"
    # "" keeps the choice of the launcher (max, or host under KVM).
    cpu: str = ""
    firmware: str = "ovmf"
    mem_gb: int = 4
    smp: int = 1
    # Lanes of tools/nonos_qemu (lane_devices.py, lane_disks.py).
    lanes: tuple = ()
    tpm: bool = False
    # A blank NVMe disk beside the stick (nonos-qemu --install-target).
    nvme: bool = False
    # The data disk, which holds the store, on the xHCI controller as USB
    # mass storage in place of virtio-blk (nonos-qemu --usb-data).
    usb_data: bool = False
    # A second SATA disk on the ICH9 AHCI of the q35, port 1 (the stick is port 0).
    sata: bool = False
    # The sealed stick alone, on the xHCI controller as USB mass storage
    # (nonos-qemu --stick --usb): the store a desktop image boots from is
    # then served by driver.xhci0 and driver.usb_msc0.
    stick_usb: bool = False
    # Lines the kernel or a driver must write once it serves the device.
    expect: tuple = ()
    # The devices this row is the evidence for, as the matrix lists them.
    covers: tuple = field(default=())
    # Services the image must spawn for the row to test its device at all.
    spawn: tuple = ()
    # Which built image the row boots: the selftest image, or its twin with
    # the wired NIC drivers (IMAGE_FEATURES).
    image: str = "selftest"

    @property
    def attack(self):
        """Whether the image of the row carries the attack suite."""
        return self.image in ATTACK_IMAGES

    def describe(self):
        """The configuration as the record and the page show it."""
        return {
            "arch": self.arch, "machine": self.machine, "cpu": self.cpu or "launcher default",
            "firmware": self.firmware, "mem_gb": self.mem_gb, "smp": self.smp,
            "lanes": list(self.lanes), "tpm": self.tpm, "nvme": self.nvme, "sata": self.sata,
            "usb_data": self.usb_data, "stick_usb": self.stick_usb,
            "covers": list(self.covers), "image": self.image,
        }


def vary(base, name, axis, **changes):
    return replace(base, name=name, axis=axis, **changes)
