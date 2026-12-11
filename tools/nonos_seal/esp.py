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

"""Assemble the EFI System Partition tree from signed boot inputs."""

import os
import shutil

ESP_FILES = "EFI/nonos"
BOOT_CFG = b"timeout=0\ndefault=nonos\n"
STARTUP_NSH = b"\\EFI\\BOOT\\BOOTX64.EFI\r\n"

# The path the loader reads for the firmware package
# (nonos-bootloader/src/entry/firmware_package.rs, scripts/mediatek_firmware.py).
FIRMWARE_DIR = f"{ESP_FILES}/firmware/mediatek"


def esp(out, loader, kernel, loader_trailer, boot_root, approval, firmware=None, floor_approval=None):
    """Create the EFI System Partition tree from boot inputs and approvals.

    Copy pinned firmware when its directory is present. The caller supplies
    the output directory and paths to the signed boot files."""
    root = os.path.join(out, "esp")
    shutil.rmtree(root, ignore_errors=True)
    os.makedirs(os.path.join(root, "EFI/BOOT"))
    os.makedirs(os.path.join(root, ESP_FILES))
    place = {"EFI/BOOT/BOOTX64.EFI": loader, f"{ESP_FILES}/kernel.bin": kernel,
             f"{ESP_FILES}/bootloader.trailer": loader_trailer, f"{ESP_FILES}/boot_root.approval": boot_root}
    if approval:
        place[f"{ESP_FILES}/kernel.approval"] = approval
    if floor_approval:
        place[f"{ESP_FILES}/floor.approval"] = floor_approval
    if firmware and os.path.isdir(firmware):
        os.makedirs(os.path.join(root, FIRMWARE_DIR))
        for name in sorted(os.listdir(firmware)):
            if os.path.isfile(os.path.join(firmware, name)):
                place[f"{FIRMWARE_DIR}/{name}"] = os.path.join(firmware, name)
    else:
        print("  WARNING: no firmware package to place; mt7921e will report it missing")
    for rel, src in place.items():
        shutil.copyfile(src, os.path.join(root, rel))
    with open(os.path.join(root, ESP_FILES, "boot.cfg"), "wb") as f:
        f.write(BOOT_CFG)
    with open(os.path.join(root, "startup.nsh"), "wb") as f:
        f.write(STARTUP_NSH)
    return root
