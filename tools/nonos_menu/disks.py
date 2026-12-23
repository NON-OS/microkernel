# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The disks a USB stick may be, and the images there are to write. Only a
hint: make usb asks for the disk again and refuses what is no disk."""

import os
import subprocess
import sys

from nonos_need.facts import DEV_IMAGES, SEALED_IMAGES, images

OWN_STICK = "target/nonos.img"          # make nonos-mk-usb-img packs an own image here


def written(root):
    """The images of this checkout a stick can take, sealed ones first."""
    own = [OWN_STICK] if os.path.isfile(os.path.join(root, OWN_STICK)) else []
    return images(root, SEALED_IMAGES) + own + images(root, DEV_IMAGES)


def read(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as f:
            return f.read().strip()
    except OSError:
        return ""


def removable(sys_block=None, platform=sys.platform):
    """[(device, what it is)] of the removable disks this machine sees."""
    if platform == "darwin":
        try:
            r = subprocess.run(["diskutil", "list", "external", "physical"], capture_output=True, text=True, timeout=10, check=False)
        except (OSError, subprocess.TimeoutExpired):
            return []
        return [(line.split()[0], "external disk") for line in r.stdout.splitlines() if line.startswith("/dev/disk")]
    try:
        sys_block = sys_block or "/sys/block"
        names = sorted(os.listdir(sys_block))
    except OSError:
        return []
    out = []
    for path in (os.path.join(sys_block, name) for name in names):
        sectors = read(os.path.join(path, "size"))
        usb = "/usb" in os.path.realpath(path)
        if sectors.isdigit() and int(sectors) and (usb or read(os.path.join(path, "removable")) == "1"):
            name = " ".join(read(os.path.join(path, "device", part)) for part in ("vendor", "model")).strip()
            out.append(("/dev/" + os.path.basename(path), f"{name or 'removable disk'}, {int(sectors) * 512 // 10 ** 9} GB"))
    return out
