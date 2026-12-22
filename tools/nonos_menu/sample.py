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

"""A small fixed catalogue for the tests of the menu and its golden screens:
fixed, so a capsule added to the tree changes no golden file."""

from . import Choice
from .catalogue import Meta
from .model import Model

AREAS = {
    "System capsules": [("vfs", "nonos-capsule-vfs"), ("clock", "nonos-capsule-clock"),
                        ("lab-probe", "nonos-capsule-lab-probe")],
    "Drivers": [("driver-xhci", "nonos-capsule-driver-xhci"), ("driver-ehci", "nonos-capsule-driver-ehci"),
                ("driver-usb-hid", "nonos-capsule-driver-usb-hid"), ("driver-nvme", "nonos-capsule-driver-nvme"),
                ("driver-virtio-net", "nonos-capsule-driver-virtio-net")],
    "Network stack": [("net-raw", "nonos-capsule-net-raw"), ("net-dns", "nonos-capsule-net-dns")],
    "Applications": [("terminal", "nonos-capsule-terminal")],
}
ABOUT = {
    "vfs": "capsule_vfs is the file store of the desktop, the vfs_pool service.",
    "driver-xhci": "capsule_driver_xhci is the USB 3 host-controller capsule.",
    "driver-usb-hid": "capsule_driver_usb_hid is the USB HID class capsule.",
    "lab-probe": "The lab probe, which asks net.raw for raw sockets.",
}
NEEDS = {"nonos-capsule-lab-probe": ["nonos-capsule-net-raw"]}
PROFILES = [("qemu", "the desktop for virtual machines", "standard-qemu", ["microkernel-desktop-gui"])]


def meta():
    out = {}
    for slugs in AREAS.values():
        for slug, feature in slugs:
            d = "userland/capsule_" + slug.replace("-", "_")
            out[slug] = Meta(slug, d, {"CAPSULE_FEATURE": feature, "CAPSULE_HANDLE": slug.replace("-", "."),
                                       "CAPSULE_REQUIRED_CAPS": "0x18"}, ABOUT.get(slug, ""))
    return out


def model(on=("vfs", "clock", "driver-xhci", "driver-usb-hid", "net-dns", "terminal"), seeded=None):
    choice = Choice(AREAS, ["vfs"], on, rollback="1")
    picked = seeded if seeded is not None else []
    return Model(choice, meta(), NEEDS, PROFILES, "0.9.4", reseed=picked.append, profile="custom")
