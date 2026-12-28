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
"""A USB mass-storage stick on the xHCI controller, for a cell's store, and
what its boot must say of it.

A boot served from the loader's copy of the store never asks the disk, so
the USB cells boot a kernel with the disk probe (src/hardware/block_device/
probe.rs, the usb profile), whose one read makes the block layer pick the
stick: a stick of 512-byte blocks is settled on and the sector read matches
the loader's copy; one of other blocks is passed over by name
(src/hardware/block_device/rows/usb_msc_fit.rs)."""

import re

STORE = "[BLOCK] NONOS disk on USB mass storage (driver.usb_msc0)"
BOUND = re.compile(r"\[USB-MSC\] port \d+: bound, \d+ blocks of (\d+) bytes")
PROBE = re.compile(r"\[DISK-PROBE\] [^\n]*")
MATCHES = "[DISK-PROBE] a store sector read from the disk matches the loader's copy"


def passed_over(block):
    return f"[BLOCK] USB mass-storage device uses {block}-byte blocks; only 512 is addressed, not used"


def verdict(cell, text):
    """Why the stick of a USB cell was not served as its blocks call for."""
    if not cell.usb_block:
        return []
    bad = []
    bound = BOUND.search(text)
    if not bound:
        bad.append("driver.usb_msc0 never bound the stick")
    elif int(bound.group(1)) != cell.usb_block:
        bad.append(f"stick bound with {bound.group(1)}-byte blocks, {cell.usb_block} given")
    if cell.usb_block != 512:
        if passed_over(cell.usb_block) not in text:
            bad.append(f"the {cell.usb_block}-byte stick was never passed over by name")
        if STORE in text:
            bad.append("the block layer settled on a stick it cannot address")
        return bad
    if STORE not in text:
        bad.append("the block layer did not settle on the USB stick")
    if MATCHES not in text:
        said = PROBE.search(text)
        bad.append(f"the disk probe said: {said.group(0)}" if said else "the disk probe never read the stick")
    return bad


# How long a USB cell waits for the lines of its stick once the boot is
# ready: the disk probe says what it read, or that the stick gave nothing,
# within a minute of its first tick (probe_rule.rs GIVE_UP_MS), and the
# stick driver gives a device thirty seconds to come ready.
WAIT_SECS = 120


def lines(cell):
    """What a USB cell waits for after readiness: the disk probe on a stick
    the kernel can address, the line passing it over on one it cannot."""
    if not cell.usb_block:
        return []
    return ["[DISK-PROBE] "] if cell.usb_block == 512 else [passed_over(cell.usb_block)]


def usb_stick(argv, path, block):
    """The stick on the xHCI controller the extra devices carry, or on one of
    its own when they carry none, first to boot: the machine starts from it
    (stick.py)."""
    stick = "usb-storage,bus=xhci.0,drive=usbstick,removable=on,bootindex=0"
    if block != 512:
        stick += f",logical_block_size={block},physical_block_size={block}"
    controller = [] if any(a.startswith("qemu-xhci,id=xhci") for a in argv) else ["-device", "qemu-xhci,id=xhci"]
    return controller + ["-drive", f"file={path},if=none,id=usbstick,format=raw", "-device", stick]
