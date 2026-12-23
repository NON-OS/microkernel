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
"""The read-only package drives (docs/userland/package-drive): a packages
drive (a toolchain, mounted at /pkg) and a models drive (those of engine.tide), each
attached read-only on its own virtio-blk device. The kernel finds each by the
magic and the role in its header, not by its place on the bus, so the order
here does not matter. An image whose header is not a package drive of the
role asked is refused before QEMU starts."""

import os

MAGIC = b"NONOSPKD"
ROLES = {"packages": 1, "models": 2}


def role_of(path):
    """The role byte 12 of the header names of the image, or None."""
    with open(path, "rb") as f:
        head = f.read(16)
    if len(head) < 16 or head[:8] != MAGIC:
        return None
    return int.from_bytes(head[12:16], "little")


def args(packages=None, models=None):
    """The QEMU words for the drives given, each checked first."""
    out = []
    for name, path in (("packages", packages), ("models", models)):
        if not path:
            continue
        if not os.path.isfile(path):
            raise SystemExit(f"--{name[:-1] if name == 'packages' else 'model'}-drive {path}: no such file")
        got = role_of(path)
        if got != ROLES[name]:
            what = "not a package drive" if got is None else f"a drive of role {got}"
            raise SystemExit(f"{path}: {what}, not a {name} drive (role {ROLES[name]})")
        ident = f"lane-pkg-{name}"
        out += ["-drive", f"file={os.path.abspath(path)},format=raw,if=none,id={ident},readonly=on",
                "-device", f"virtio-blk-pci,drive={ident},serial=NONOS-{name.upper()}"]
    return out


def iommu(packages=None, models=None, asked=None, dev_chain=None, target=None):
    """The IOMMU lane the machine runs: the one asked for, else intel when a
    drive or an install target is attached or the local test chain is
    forwarded, else none. The kernel lets a card beside the boot disk and
    the display claim its DMA only behind an IOMMU, so without one a second
    storage controller is never brought up."""
    if asked is not None:
        return asked
    return "intel" if packages or models or dev_chain or target else None
