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
"""The usb lane of the aarch64 machine (arm.py): an xHCI controller behind the
SMMU with the keyboard and the tablet on it, in place of the virtio pair, and
the boot disk as a stick when the image is a file. Each device has an id, so a
drive can pull it (tools/nonos-drive unplug:, plug:)."""

import os

from .iommu import THROUGH

LANE = "usb"
STICK = "usb-storage,bus=xhci.0,port=1,drive=stick,removable=on,id=lane-usb-stick"
INPUT = ("usb-kbd,bus=xhci.0,port=3,id=lane-usb-kbd", "usb-tablet,bus=xhci.0,port=4,id=lane-usb-tablet")


def controller():
    """The controller, a PCI device the SMMU of the machine stands before."""
    return ["-device", "qemu-xhci,id=xhci"]


def keys():
    """The keyboard and the tablet on the controller."""
    return [word for device in INPUT for word in ("-device", device)]


def stick(image):
    """The disk image `image` as the stick to boot. It is a block node, not a
    drive: QEMU drops a drive with the device that is pulled, and a node stays
    for the device plugged back in."""
    path = os.path.abspath(image).replace(",", ",,")
    return ["-blockdev", f"driver=raw,node-name=stick,file.driver=file,file.filename={path}",
            "-device", f"{STICK},bootindex=0"]


def boot_disk(esp, usb):
    """The ESP directory `esp` on a virtio disk or, with `usb`, the disk image
    `esp` as a stick."""
    if usb and os.path.isfile(esp):
        return stick(esp)
    if not os.path.isdir(esp):
        raise NotADirectoryError(f"--image for --arch aarch64 is an ESP directory, such as target/esp-aarch64 from "
                                 f"make nonos-mk-arm-esp, or a disk image with --lane usb: {esp}")
    return ["-drive", f"if=none,id=esp,format=raw,file=fat:rw:{os.path.abspath(esp)}",
            "-device", f"virtio-blk-pci,drive=esp{THROUGH}"]
