# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The devices of this computer and the driver that serves each: what Linux
lists under /sys, held against the table of parts the hardware pages are made
from (docs/hardware/coverage-parts.tsv)."""

import os
from dataclasses import dataclass

TABLE = "docs/hardware/coverage-parts.tsv"
# The PCI classes that need a driver, in words; the rest of a computer (bridges,
# the processor's own parts) the kernel serves itself.
KINDS = {"0100": "SCSI disks", "0101": "IDE disks", "0104": "RAID disks", "0106": "SATA disks", "0108": "NVMe disk", "0109": "UFS disk",
         "0180": "Disk controller", "0200": "Network card", "0280": "Wi-Fi card", "0300": "Graphics card", "0302": "Graphics card",
         "0380": "Graphics card", "0401": "Sound card", "0403": "Sound card", "0805": "SD card reader", "0c03": "USB ports",
         "0c80": "Input bus", "1180": "Sensor"}
VIRTIO = {"1000": "virtio-net", "1041": "virtio-net", "1001": "virtio-blk", "1042": "virtio-blk", "1005": "virtio-rng", "1044": "virtio-rng",
          "1050": "virtio-gpu"}
VIRTUAL = {"virtio-net": "Network card", "virtio-blk": "Disk", "virtio-rng": "Random numbers", "virtio-gpu": "Graphics card"}


@dataclass(frozen=True)
class Device:
    where: str          # its place on the bus
    what: str           # in words
    ids: str            # vendor:device
    slugs: tuple        # the components that drive it


def said(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            return f.read().strip()
    except OSError:
        return ""


def table(root):
    """[(ids, feature)] of the parts a component drives."""
    out = []
    for line in said(os.path.join(root, TABLE)).splitlines():
        cells = line.split("\t")
        if len(cells) == 9 and not line.startswith("#") and cells[6].startswith("nonos-capsule-"):
            out.append((cells[4].split(), cells[6]))
    return out


def matches(ident, code, ids):
    """Whether an id of the table is this device: vendor:device, or its class."""
    parts = [code[i:i + 2] for i in (0, 2, 4)]
    for word in ids:
        if word.startswith("class:"):
            want = word[6:].lower().split("/")
            if parts[:len(want)] == want:
                return True
        elif word.lower() == ident:
            return True
    return False


def devices(root, cat, base=""):
    """[Device] of this computer, or None where the system does not list them."""
    try:
        base = base or "/sys/bus/pci/devices"
        names = sorted(os.listdir(base))
    except OSError:
        return None
    known, out = table(root), []
    for name in names:
        vendor, device, code = (said(os.path.join(base, name, f))[2:].lower() for f in ("vendor", "device", "class"))
        ident = f"{vendor}:{device}"
        slugs = [cat.by_feature[f] for ids, f in known if matches(ident, code.ljust(6, "0"), ids) and f in cat.by_feature]
        virtio = VIRTIO.get(device) if vendor == "1af4" else None
        if virtio:
            slugs = [s for s in ("driver-" + virtio, virtio, virtio + "-pci") if s in cat.metas][:1] or slugs
        what = VIRTUAL.get(virtio) or KINDS.get(code[:4])
        if what:
            out.append(Device(name, what, ident, tuple(dict.fromkeys(slugs))))
    return out


def only(choice, cat, found):
    """`choice` with the drivers the devices `found` need, those a start in a
    window needs, and no other; a keyboard and USB stay, for what is plugged in."""
    drivers = set(cat.group("driver"))
    keep = {s for d in found for s in d.slugs}
    for s in choice.on & drivers:
        if s in cat.mandatory or cat.metas[s].provides[:1] in (("keyboard",), ("pointer",), ("usb-host",)) or not cat.metas[s].provides:
            keep.add(s)
    if "qemu" in dict(cat.seeds()):
        keep |= cat.seed("qemu") & drivers
    on = set(choice.on - drivers) | keep
    for s in sorted(keep):
        on |= set(cat.wanted(s, on))
    return choice.but(on=frozenset(on))
