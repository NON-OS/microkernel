# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A small fixed catalogue for tests and golden screens: fixed, so that a
capsule added to the tree changes none of them."""

from .capsules import Meta
from .catalogue import Catalogue
from .options import NAMES

CAPSULES = (        # slug, service, summary, the components its feature turns on, other fields
    ("vfs", "vfs_pool", "Keeps your files, on a disk or in memory.", (), {"WANTS": "disk"}),
    ("policy", "policy", "Keeps your settings and what each program may do.", (), {}),
    ("clock", "clock", "Clock, alarms, timer and stopwatch.", (), {}),
    ("lab-probe", "lab.probe", "Checks that raw sockets work on a lab network.", ("net-raw",), {"KIND": "test"}),
    ("compositor", "compositor", "Puts every window on the screen.", (), {"NEEDS": "display"}),
    ("driver-bga", "driver.bga0", "The screen on QEMU, Bochs and VirtualBox.", (), {"PROVIDES": "display"}),
    ("driver-xhci", "driver.xhci0", "USB 3 ports, and every USB port of a newer machine.", (), {"PROVIDES": "usb-host"}),
    ("driver-ehci", "driver.ehci0", "USB 2.0 ports on machines without USB 3.", (), {"PROVIDES": "usb-host"}),
    ("driver-usb-hid", "driver.usb_hid0", "USB keyboards and mice.", (), {"PROVIDES": "keyboard pointer", "NEEDS": "usb-host"}),
    ("driver-nvme", "driver.nvme0", "Reads and writes NVMe disks.", (), {"PROVIDES": "disk", "CAPS": "0x4000019"}),
    ("driver-virtio-net", "driver.virtio_net0", "The network of a QEMU or KVM virtual machine.", (), {"PROVIDES": "nic"}),
    ("net-raw", "net.raw", "Raw packets on a lab network, for research alone.", (), {}),
    ("net-core", "net.core", "The network: addresses, names and connections.", (),
     {"PROVIDES": "net.dns", "NEEDS": "nic"}),
    ("net-dns", "net.dns", "Looks up names (only without net-core).", (), {"IDLE_BESIDE": "net-core", "NEEDS": "nic"}),
    ("terminal", "app.terminal", "A Terminal with the NONOS shell and its tools.", (), {"NEEDS": "compositor"}),
    ("browser", "app.browser", "A web browser that can go through Tor or Nym.", (),
     {"NEEDS": "compositor net.dns", "CAPS": "0x1d"}),
    ("wasm", "tool.wasm", "Runs WebAssembly programs.", (), {"KIND": "runtime"}),
)


def feature(slug):
    return "nonos-capsule-" + slug


PROFILES = [("qemu", "the desktop for virtual machines", "standard-qemu", ["microkernel-small", "capsule-serial-debug"], []),
            ("server", "a machine with no screen", "production", ["microkernel-small", "nonos-log-tail", "capsule-serial-debug", "nonos-extra"],
             [feature("terminal"), "capsule-serial-debug"])]


def catalogue(more=()):
    metas = {}
    table = {"microkernel-core": [], "microkernel-small": ["microkernel-core", *map(feature, ("terminal", "compositor", "driver-bga"))],
             "nonos-lab": [], **{name: [] for name in NAMES}}
    for slug, handle, about, turns_on, more_fields in CAPSULES + tuple(more):
        fields = {"CAPSULE_FEATURE": feature(slug), "CAPSULE_HANDLE": handle, "CAPSULE_SUMMARY": about,
                  "CAPSULE_REQUIRED_CAPS": more_fields.get("CAPS", "0x18"),
                  "CAPSULE_SERVICE_ENDPOINT": f"service:1:{handle}"}
        fields.update({"CAPSULE_" + k: v for k, v in more_fields.items() if k != "CAPS"})
        metas[slug] = Meta(slug, "userland/capsule_" + slug.replace("-", "_"), fields)
        table[feature(slug)] = [feature(n) for n in turns_on]
    table[feature("net-raw")] = ["nonos-lab"]
    metas["font-pack"] = Meta("font-pack", "userland/capsule_font_pack", {"CAPSULE_FEATURE": feature("font-pack")})
    return Catalogue(metas, table, PROFILES, caps={"CORE_EXEC": 1, "NETWORK": 4, "IPC": 8, "MEMORY": 16, "STORE_WRITE": 1 << 26})
