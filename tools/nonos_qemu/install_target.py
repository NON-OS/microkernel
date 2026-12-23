# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The blank disk --install-target attaches. The file is kept between boots
so --installed can boot what the installer wrote; a size asked for later
that differs from the file would silently test the old disk, so it stops."""

import os


def attach(target, gb):
    """Make the sparse target of gb GiB, or check that the kept one is
    that size. Returns the reason to stop, or None."""
    want = gb << 30
    if not os.path.exists(target):
        with open(target, "wb") as f:
            f.truncate(want)
        return None
    have = os.path.getsize(target)
    if have != want:
        return f"install target {target} is {have} bytes, not {gb} GiB: remove it first"
    return None


SECTOR = 512
# d2f862a1-c9ef-4427-b765-b5abdb9e9002 as the GPT stores it
# (src/hardware/block_device/gpt/tools.rs).
TOOLS_TYPE = bytes.fromhex("a162f8d2efc92744b765b5abdb9e9002")
ENTRIES_MAX = 256


def carries_tools(image):
    """Whether the primary GPT of image names a NONOS-TOOLS partition. Only
    --stick boots that table: the other boot copies the store alone and drops
    the table, so its toolchains would never reach the installer."""
    with open(image, "rb") as f:
        f.seek(SECTOR)
        head = f.read(92)
        if len(head) < 92 or head[:8] != b"EFI PART":
            return False
        lba = int.from_bytes(head[72:80], "little")
        count = min(int.from_bytes(head[80:84], "little"), ENTRIES_MAX)
        size = int.from_bytes(head[84:88], "little")
        if size < 16:
            return False
        f.seek(lba * SECTOR)
        table = f.read(count * size)
    return any(table[i:i + 16] == TOOLS_TYPE for i in range(0, len(table) - 15, size))
