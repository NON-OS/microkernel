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

"""Pack release USB and ISO images from an EFI System Partition."""

import os
import shutil

from . import gpt_ids, toolchains
from .esp import ESP_FILES as ESP_FILES, esp as esp
from .store import store_entries as store_entries, upstream_file as upstream_file

# The stick is laid out as an installed disk is: the store at LBA 256, below
# the disk plan at 120 MiB, and the ESP from 128 MiB
# (userland/nonos_disk_map/src/places.rs).
STORE_LBA = "256"
USB_MB, ESP_MB = 384, 128
# The Qwen tier the stick carries, so Qwen answers offline on any machine.
# It is laid past the ESP under a live plan (src/fs/blockfs_volume/
# plan_types.rs): the stick keeps no volume, and the kernel imports the
# tier into the volume of the session in RAM only when its digest is the one the
# signed catalogue pins. Every other tier is chosen and fetched.
STICK_TIER = "qwen3-0.6b"
MODELS = "target/models/files"
# Kept empty after the last import, where the backup of the partition table goes.
GPT_TAIL = 2048
# Every timestamp that reaches an image is pinned, so the image bytes
# carry no clock.
IMAGE_DATE, IMAGE_TOUCH, FAT_SERIAL = "2026010100000000", "202601010000.00", "4e4f4e4f"
IMAGE_EPOCH = "1767225600"  # IMAGE_DATE as seconds since 1970, UTC
IMAGE_ENV = {"SOURCE_DATE_EPOCH": IMAGE_EPOCH, "TZ": "UTC"}
# Explicit copy count overrides the host configuration and MTOOLS_NFATS.
FAT_FORMAT = ("-N", FAT_SERIAL, "-d", "2", "-F", "::")


def usb_size_mb(esp_root):
    """Size the disk for the packed files, FAT tables and directory entries."""
    mib = 1 << 20
    # Reserve one maximum FAT32 cluster per file and directory for rounding
    # and long names. Two four-byte FAT entries per 512 bytes cost at most 1/64.
    allocated = 0
    for directory, _, names in os.walk(esp_root):
        allocated += (len(names) + 1) * 32768
        allocated += sum(os.path.getsize(os.path.join(directory, name)) for name in names)
    needed = allocated + (allocated + 63) // 64 + mib
    return max(USB_MB, ESP_MB + (needed + mib - 1) // mib)


def usb(step, out, esp_root, entries, tools=None, bundles=(), records=None):
    """Pack a GPT image from the ESP, store entries and the NONOS-TOOLS bundles
    held to `records`, the file its kernel bakes (toolchains.RECORDS when
    None), or propagate a packing error."""
    img = os.path.join(out, "nonos.img")
    with open(img, "wb") as f:
        f.truncate(usb_size_mb(esp_root) << 20)
    step.run("sgdisk", *gpt_ids.table(esp_root, ESP_MB * 2048, "NONOS-ESP"), img)
    part = f"{img}@@{ESP_MB}M"
    # Every ESP file carries the image date, and mtools dates what it makes
    # by SOURCE_DATE_EPOCH, so no FAT entry holds the clock of the build.
    step.run("find", esp_root, "-exec", "touch", "-h", "-t", IMAGE_TOUCH, "{}", "+", env=IMAGE_ENV)
    step.run("mformat", "-i", part, *FAT_FORMAT, env=IMAGE_ENV)
    step.run("python3", "tools/nonos-fat-fill", "--image", part, "--to", "::/EFI", os.path.join(esp_root, "EFI"),
             env=IMAGE_ENV)
    step.run("mcopy", "-i", part, "-m", os.path.join(esp_root, "startup.nsh"), "::/", env=IMAGE_ENV)
    step.run("python3", "tools/nonos-store-pack", "--image", img, "--lba", STORE_LBA, *entries)
    stick_tier(step, img, toolchains.stick(step, tools, img, bundles, records))
    return img


def tier_files(step, root="."):
    """The files of the stick tier, from the checkout. They are named before
    any long step (needs.py, nonos-need seal), so a release has them by now
    and fetches nothing; only a development seal, which goes on without its
    inputs, still fetches them here."""
    import sys
    sys.path.insert(0, "tools")
    from nonos_qwen_tier import stick
    if stick.wanting(root, STICK_TIER):
        step.run("python3", "tools/nonos-qwen-tier.py", "fetch", STICK_TIER, "--dir", MODELS)
    return [rel for rel, _, _ in stick.files(STICK_TIER)]


def stick_tier(step, img, tools_extent=None):
    """Lay the pinned tier files past the ESP and NONOS-TOOLS, and move the backup GPT."""
    import sys
    sys.path.insert(0, "tools")
    files = tier_files(step)
    step.run("python3", "tools/nonos-data-plan.py", img, "--live-at", str(os.path.getsize(img) // 512),
             *[x for f in files for x in ("--import", f)])
    toolchains.refuse_meeting(img, tools_extent)
    with open(img, "r+b") as f:
        f.truncate(f.seek(0, os.SEEK_END) + GPT_TAIL * 512)
    step.run("sgdisk", "-e", img)


def iso(step, out, esp_root):
    """Pack a bootable ISO from the ESP or propagate a packing error."""
    work = os.path.join(out, "isoroot")
    shutil.rmtree(work, ignore_errors=True)
    shutil.copytree(os.path.join(esp_root, "EFI"), os.path.join(work, "EFI"))
    size = sum(os.path.getsize(os.path.join(d, n)) for d, _, ns in os.walk(work) for n in ns)
    boot = os.path.join(work, "efiboot.img")
    with open(boot, "wb") as f:
        f.truncate(((size >> 20) + 16) << 20)
    step.run("find", work, "-exec", "touch", "-t", IMAGE_TOUCH, "{}", "+", env=IMAGE_ENV)
    step.run("mformat", "-i", boot, *FAT_FORMAT, env=IMAGE_ENV)
    step.run("python3", "tools/nonos-fat-fill", "--image", boot, "--to", "::/EFI", os.path.join(work, "EFI"),
             env=IMAGE_ENV)
    # Only the El Torito image goes on the ISO: the loader reads the kernel
    # from the FAT volume it booted from, so a loose EFI/ beside it is unread.
    shutil.rmtree(os.path.join(work, "EFI"))
    step.run("touch", "-t", IMAGE_TOUCH, boot, work, env=IMAGE_ENV)
    target = os.path.join(out, "nonos.iso")
    # Normalize Rock Ridge ownership and modes as well as the volume clock.
    step.run("xorriso", "-as", "mkisofs", "-r", "-J", "-V", "NONOS", "-e", "efiboot.img", "-no-emul-boot",
             f"--modification-date={IMAGE_DATE}", "-o", target, work, env=IMAGE_ENV)
    shutil.rmtree(work)
    return target
