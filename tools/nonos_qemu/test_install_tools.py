# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""An image that ships toolchains carries them in its NONOS-TOOLS partition,
which only a --stick boot keeps, so an install target beside any other boot
would install without them. Nothing here starts QEMU."""

import os
import re
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_qemu import install_target  # noqa: E402

OTHER_TYPE = bytes.fromhex("28732ac11ff8d211ba4b00a0c93ec93b")


def image(path, types, signature=b"EFI PART", entry_size=128):
    head = bytearray(92)
    head[:8] = signature
    head[72:80] = (2).to_bytes(8, "little")
    head[80:84] = len(types).to_bytes(4, "little")
    head[84:88] = entry_size.to_bytes(4, "little")
    table = b"".join(t.ljust(entry_size, b"\0") for t in types)
    with open(path, "wb") as f:
        f.write(bytes(512) + bytes(head).ljust(512, b"\0") + table)
    return path


class CarriesTools(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.path = os.path.join(self.dir.name, "nonos.img")

    def tearDown(self):
        self.dir.cleanup()

    def test_a_table_naming_the_tools_type_carries_tools(self):
        image(self.path, [OTHER_TYPE, install_target.TOOLS_TYPE])
        self.assertTrue(install_target.carries_tools(self.path))

    def test_a_table_without_it_carries_none(self):
        image(self.path, [OTHER_TYPE, OTHER_TYPE])
        self.assertFalse(install_target.carries_tools(self.path))

    def test_a_disk_with_no_gpt_carries_none(self):
        image(self.path, [install_target.TOOLS_TYPE], signature=b"NOT A PT")
        self.assertFalse(install_target.carries_tools(self.path))

    def test_the_type_is_read_at_each_entry_size(self):
        image(self.path, [OTHER_TYPE, install_target.TOOLS_TYPE], entry_size=192)
        self.assertTrue(install_target.carries_tools(self.path))

    def test_the_type_is_the_one_the_kernel_looks_for(self):
        rust = os.path.join(HERE, "..", "..", "src", "hardware", "block_device", "gpt", "tools.rs")
        with open(rust) as f:
            body = re.search(r"NONOS_TOOLS: \[u8; 16\] = \[(.*?)\];", f.read(), re.S).group(1)
        kernel = bytes(int(b, 16) for b in re.findall(r"0x([0-9A-Fa-f]{2})", body))
        self.assertEqual(install_target.TOOLS_TYPE, kernel)

    def test_the_launcher_refuses_a_target_beside_a_boot_that_drops_them(self):
        with open(os.path.join(HERE, "x86.py")) as f:
            source = f.read()
        self.assertRegex(source, re.compile(
            r"if a\.install_target and install_target\.carries_tools\(source\):\n\s+sys\.exit\("))


if __name__ == "__main__":
    unittest.main()
