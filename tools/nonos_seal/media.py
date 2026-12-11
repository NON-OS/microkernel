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

"""Phase 5, the media: the EFI system partition, the package store, the USB
image and the ISO. The ESP holds exactly the files the installer writes to a
disk (userland/nonos_disk/src/image/nonos.rs), with the same boot.cfg and
startup.nsh, so the live stick and the installed disk boot the same files."""

import json
import os
import shutil
import subprocess
import sys

from . import capsules, gpt_ids

ESP_FILES = "EFI/nonos"
BOOT_CFG = b"timeout=0\ndefault=nonos\n"
STARTUP_NSH = b"\\EFI\\BOOT\\BOOTX64.EFI\r\n"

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
# Every timestamp that reaches an image is pinned, so the bytes of the media
# carry no clock.
IMAGE_DATE, IMAGE_TOUCH, FAT_SERIAL = "2026010100000000", "202601010000.00", "4e4f4e4f"
IMAGE_EPOCH = "1767225600"  # IMAGE_DATE as seconds since 1970, UTC


# The place of the firmware package on the medium, where the loader reads it
# (nonos-bootloader/src/entry/firmware_package.rs, scripts/mediatek_firmware.py).
FIRMWARE_DIR = f"{ESP_FILES}/firmware/mediatek"


def esp(out, loader, kernel, loader_trailer, boot_root, approval, firmware=None, floor_approval=None):
    """The ESP. `firmware` is the artifact tree firmware/mediatek (the pinned
    files and their licence), placed beside the image and never in it; without
    it the medium boots and mt7921e reports the package missing.
    `floor_approval` is the approvals of the rollback floor (floor_gate.py)."""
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


def store_entries(store, capsules_out, linux_out, catalogue, enabled, out):
    """The store make declares (tools/nix/store.json), each file found where
    the flake built it: a capsule ELF in the capsules output, a Linux program
    in the userland output, the wallpaper collection packed into `out`,
    anything else in the tree. The collection goes in only when the image has
    the wallpaper catalog that reads it."""
    by_bin = {f"{e['dir']}/target/{e['target']}/release/{e['bin']}": os.path.join(capsules_out, e["slug"], e["bin"])
              for e in catalogue}
    with open("tools/nix/store.json") as f:
        groups = json.load(f)
    entries = []
    wanted = [g for g in ("demo", "media", "linux") if store.get(g, True)]
    # The development tests' files go only where their capsules were enrolled.
    if capsules.DEVELOPMENT:
        wanted.append("dev")
    # The test suite of CPython is asked for, never assumed (a zip the desktop never uses).
    if store.get("cpython_tests", False):
        wanted.append("cpython_tests")
    # The std test suite likewise, and only where its capsule was enrolled: a
    # release that asks for it is refused, never sealed without it.
    if store.get("std_tests", False):
        if not capsules.DEVELOPMENT:
            sys.exit("  nonos.toml: [store] std_tests is for development images only; "
                     "a release seal refuses it")
        wanted.append("std_tests")
    # The wasm spec tests, wasm and the suite likewise (userland/capsule_wasm_spec).
    if store.get("wasm_spec", False):
        if not capsules.DEVELOPMENT:
            sys.exit("  nonos.toml: [store] wasm_spec is for development images only; "
                     "a release seal refuses it")
        wanted.append("wasm_spec")
    if "nonos-capsule-wallpaper-catalog" in enabled:
        wanted.append("wallpapers")
    for group in wanted:
        for entry in groups[group]:
            src = entry["file"]
            if src in by_bin:
                src = by_bin[src]
            elif src.startswith("target/upstream-"):
                src = upstream_file(capsules_out, src)
            elif src.startswith("target/linux-userland/"):
                src = os.path.join(linux_out, os.path.relpath(src, "target/linux-userland"))
            elif src == "target/wallpapers/collection":
                src = os.path.join(out, "wallpapers", "collection")
                subprocess.run(["python3", "tools/nonos-wallpaper-pack", "pack", src], check=True)
            entries += ["--entry", f"{entry['path']}={src}"]
    return entries


def upstream_file(capsules_out, src):
    """The file of a tool beside its binary (the standard library of CPython, and the
    pip.conf at its prefix), in the output of the tool capsule: whatever its
    place under target/upstream-<slug>/, not only under lib/."""
    slug, rest = src[len("target/upstream-"):].split("/", 1)
    return os.path.join(capsules_out, slug, rest)


def usb(step, out, esp_root, entries):
    img = os.path.join(out, "nonos.img")
    with open(img, "wb") as f:
        f.truncate(USB_MB << 20)
    step.run("sgdisk", *gpt_ids.table(esp_root, ESP_MB * 2048, "NONOS-ESP"), img)
    part = f"{img}@@{ESP_MB}M"
    # Every ESP file carries the image date, and mtools dates what it makes
    # by SOURCE_DATE_EPOCH, so no FAT entry holds the clock of the build.
    dated = {"SOURCE_DATE_EPOCH": IMAGE_EPOCH, "TZ": "UTC"}
    step.run("find", esp_root, "-exec", "touch", "-h", "-t", IMAGE_TOUCH, "{}", "+", env=dated)
    step.run("mformat", "-i", part, "-N", FAT_SERIAL, "-F", "::", env=dated)
    step.run("python3", "tools/nonos-fat-fill", "--image", part, "--to", "::/EFI", os.path.join(esp_root, "EFI"),
             env=dated)
    step.run("mcopy", "-i", part, "-m", os.path.join(esp_root, "startup.nsh"), "::/", env=dated)
    step.run("python3", "tools/nonos-store-pack", "--image", img, "--lba", STORE_LBA, *entries)
    stick_tier(step, img)
    return img


def stick_tier(step, img):
    """Lays STICK_TIER pinned files past the ESP, under a live plan, and
    moves the backup of the partition table to the new end of the stick."""
    import sys
    sys.path.insert(0, "tools")
    from nonos_qwen_tier.pins import pins
    from nonos_qwen_tier.upstream import upstream
    step.run("python3", "tools/nonos-qwen-tier.py", "fetch", STICK_TIER, "--dir", MODELS)
    files = [os.path.join(MODELS, upstream(name)) for name, _, _ in pins()[STICK_TIER]]
    step.run("python3", "tools/nonos-data-plan.py", img, "--live-at", str(USB_MB * 2048),
             *[x for f in files for x in ("--import", f)])
    with open(img, "r+b") as f:
        f.truncate(f.seek(0, os.SEEK_END) + GPT_TAIL * 512)
    step.run("sgdisk", "-e", img)


def iso(step, out, esp_root):
    work = os.path.join(out, "isoroot")
    shutil.rmtree(work, ignore_errors=True)
    shutil.copytree(os.path.join(esp_root, "EFI"), os.path.join(work, "EFI"))
    size = sum(os.path.getsize(os.path.join(d, n)) for d, _, ns in os.walk(work) for n in ns)
    boot = os.path.join(work, "efiboot.img")
    with open(boot, "wb") as f:
        f.truncate(((size >> 20) + 16) << 20)
    step.run("find", work, "-exec", "touch", "-t", IMAGE_TOUCH, "{}", "+")
    step.run("mformat", "-i", boot, "-N", FAT_SERIAL, "-F", "::")
    step.run("python3", "tools/nonos-fat-fill", "--image", boot, "--to", "::/EFI", os.path.join(work, "EFI"))
    # Only the El Torito image goes on the ISO: the loader reads the kernel
    # from the FAT volume it booted from, so a loose EFI/ beside it is unread.
    shutil.rmtree(os.path.join(work, "EFI"))
    step.run("touch", "-t", IMAGE_TOUCH, boot, work)
    target = os.path.join(out, "nonos.iso")
    # xorriso dates what it makes (the boot catalog) by SOURCE_DATE_EPOCH, else the clock.
    step.run("xorriso", "-as", "mkisofs", "-R", "-J", "-V", "NONOS", "-e", "efiboot.img", "-no-emul-boot",
             f"--modification-date={IMAGE_DATE}", "-o", target, work, env={"SOURCE_DATE_EPOCH": IMAGE_EPOCH})
    shutil.rmtree(work)
    return target
