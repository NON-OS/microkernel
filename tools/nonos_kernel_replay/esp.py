# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""EFI/nonos/kernel.bin: read from a sealed image, and swapped on the system
partition the QEMU of nix run .#qemu boots.

The image is read where nix run .#qemu reads its system partition, ESP_MB
into the stick (tools/nonos_qemu/disk.py), with the FAT reader of
image-twice: nothing is mounted and nothing in the image is written. QEMU
boots that partition from a folder it copies the files into, target/qemu/esp,
and keeps it with --keep-machine; the swap writes kernel.bin there only."""

import struct
from pathlib import Path

from nonos_image_twice.fat import FatError, Volume, entries
from nonos_seal.media import ESP_MB

KERNEL = ("EFI", "nonos", "kernel.bin")
# The loader the firmware starts, which the loader also hands the kernel a
# copy of, for the installer (nonos-bootloader/src/entry/loader_path.rs).
LOADER = ("EFI", "BOOT", "BOOTX64.EFI")
ESP_DIR = "target/qemu/esp"


class EspError(ValueError):
    pass


def kernel_of(image):
    """The bytes of EFI/nonos/kernel.bin in the sealed image at `image`."""
    return file_of(image, KERNEL)


def file_of(image, path):
    """The bytes of the file at `path`, its names from the root, on the
    system partition of the sealed image at `image`."""
    try:
        with open(image, "rb") as f:
            f.seek(ESP_MB << 20)
            boot = f.read(512)
            if len(boot) < 512:
                raise EspError("the image ends before its system partition")
            bps, total16, total32 = struct.unpack_from("<H", boot, 11)[0], *struct.unpack_from("<H", boot, 19), \
                struct.unpack_from("<I", boot, 32)[0]
            return read(boot + f.read(bps * (total16 or total32) - 512), path)
    except EspError:
        raise
    except (OSError, ValueError) as e:
        raise EspError(f"{image}: {e}") from None


def read(part, path=KERNEL):
    """The file at `path` of the FAT volume `part`, kernel.bin unless told;
    EspError when it holds none."""
    try:
        v = Volume(part)
        raw = v.root()
        for i, name in enumerate(path):
            found = [e for n, e in entries(raw) if n.lower() == name.lower()]
            if not found:
                raise EspError(f"no {'/'.join(path[:i + 1])} on the system partition")
            e = found[0]
            first = (int.from_bytes(e[20:22], "little") << 16 | int.from_bytes(e[26:28], "little")) \
                if v.bits == 32 else int.from_bytes(e[26:28], "little")
            size = int.from_bytes(e[28:32], "little")
            last = i == len(path) - 1
            if bool(e[11] & 0x10) == last:
                raise EspError(f"{'/'.join(path[:i + 1])} is not a {'file' if last else 'folder'}")
            raw = bytes(v.read(first, size)) if last else v.read(first)
        return raw
    except FatError as e:
        raise EspError(f"the system partition does not read: {e}") from None


def place(root, data):
    """Write `data` as the kernel.bin of the system partition QEMU keeps."""
    at = Path(root) / ESP_DIR
    for name in KERNEL:
        match = [p for p in at.iterdir() if p.name.lower() == name.lower()] if at.is_dir() else []
        if not match:
            raise EspError(f"no {name} under {at}: the control boot lays the system partition first")
        at = match[0]
    if not at.is_file() or at.is_symlink():
        raise EspError(f"{at} is not a file")
    at.write_bytes(data)
    return at
