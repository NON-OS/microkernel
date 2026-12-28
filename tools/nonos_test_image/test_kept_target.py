# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The kept disk's blank target holds an install with its toolchains: the
later boots of the kept disk read the tools list the installer copies, and
on a disk too small for the tools region it copies none."""

import re
import unittest
from pathlib import Path

import nonos_test_image as ti

ROOT = Path(__file__).resolve().parents[2]
SECTOR, MIB, GIB = 512, 1 << 20, 1 << 30


def const(path, name):
    """The value of `pub const NAME: u64 = ...;`, a number or N << M."""
    text = (ROOT / path).read_text()
    expr = re.search(rf"pub const {name}: u64 = ([0-9_ <]+);", text).group(1).replace("_", "")
    left, _, shift = expr.partition("<<")
    return int(left) << int(shift or 0)


def needed_with_tools():
    """Layout::needed for boot files that fit the smallest ESP, with the tools
    region: data floor, smallest data volume, a MiB, the ESP, the tools."""
    floor = const("userland/nonos_disk_map/src/places.rs", "DATA_FLOOR") * SECTOR
    ceiling = const("userland/nonos_toolchain_bundle/src/ceiling.rs", "REGION_CEILING")
    return floor + GIB + MIB + GIB + ceiling


class KeptTarget(unittest.TestCase):
    def test_the_kept_target_has_room_for_the_toolchains(self):
        args = ti.KEPT_MACHINE["install"]
        gb = int(args[args.index("--install-target") + 1])
        self.assertGreaterEqual(gb * GIB, needed_with_tools())


if __name__ == "__main__":
    unittest.main()
