# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A small fixed catalogue for tests and golden screens: fixed, so that a
capsule added to the tree changes none of them."""

from .capsules import Meta
from .catalogue import Catalogue

CAPSULES = (
    ("vfs", "vfs", "capsule_vfs is the file store of the desktop, the vfs_pool service.", ()),
    ("policy", "policy", "capsule_policy decides what each capsule may ask for.", ()),
    ("clock", "clock", "capsule_clock keeps the time of day for every other capsule.", ()),
    ("lab-probe", "lab.probe", "The lab probe asks net.raw for raw sockets.", ("net-raw",)),
    ("driver-xhci", "driver.xhci0", "capsule_driver_xhci is the USB 3 host-controller capsule.", ()),
    ("driver-ehci", "driver.ehci0", "capsule_driver_ehci is the USB 2 host-controller capsule.", ()),
    ("driver-usb-hid", "driver.usb_hid0", "capsule_driver_usb_hid is the USB HID class capsule.", ()),
    ("driver-nvme", "driver.nvme0", "capsule_driver_nvme reads and writes NVMe disks.", ()),
    ("driver-virtio-net", "driver.virtio_net0", "capsule_driver_virtio_net is the network card of a virtual machine.", ()),
    ("net-raw", "net.raw", "capsule_net_raw hands out raw sockets.", ()),
    ("net-dns", "net.dns", "capsule_net_dns answers names with addresses.", ()),
    ("terminal", "app.terminal", "capsule_terminal is the terminal of the desktop.", ()),
    ("browser", "app.browser", "capsule_browser shows web pages, and asks net.dns for names.", ("net-dns",)),
)


def feature(slug):
    return "nonos-capsule-" + slug


PROFILES = [("qemu", "the desktop for virtual machines", "standard-qemu", ["microkernel-small"], []),
            ("server", "a machine with no screen", "server", ["microkernel-small", "nonos-server"], [feature("terminal")])]


def catalogue(more=()):
    metas, table = {}, {"microkernel-core": [], "microkernel-small": ["microkernel-core", feature("terminal")]}
    for slug, handle, about, needs in CAPSULES + tuple(more):
        fields = {"CAPSULE_FEATURE": feature(slug), "CAPSULE_HANDLE": handle, "CAPSULE_REQUIRED_CAPS": "0x18"}
        metas[slug] = Meta(slug, "userland/capsule_" + slug.replace("-", "_"), fields, about)
        table[feature(slug)] = [feature(n) for n in needs]
    metas["font-pack"] = Meta("font-pack", "userland/capsule_font_pack", {"CAPSULE_FEATURE": feature("font-pack")})
    return Catalogue(metas, table, PROFILES)
