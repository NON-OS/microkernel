# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A --stick boot starts from a fresh copy of the sealed image, and from the
stick an earlier boot left when it is given that stick, so what that boot
kept on it is there for the next (tools/nonos-boot-walk)."""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from nonos_qemu import x86  # noqa: E402


class Stick(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.image, self.stick = os.path.join(d.name, "nonos.img"), os.path.join(d.name, "stick.img")
        with open(self.image, "wb") as f:
            f.write(b"sealed")

    def read(self, path):
        with open(path, "rb") as f:
            return f.read()

    def test_the_sealed_image_is_copied_over_what_a_boot_left(self):
        with open(self.stick, "wb") as f:
            f.write(b"kept by a boot")
        x86.lay_stick(self.image, self.stick)
        self.assertEqual(self.read(self.stick), b"sealed")

    def test_the_stick_a_boot_left_is_booted_as_it_stands(self):
        with open(self.stick, "wb") as f:
            f.write(b"kept by a boot")
        x86.lay_stick(self.stick, self.stick)
        self.assertEqual(self.read(self.stick), b"kept by a boot")

    def test_no_stick_yet_is_a_copy(self):
        x86.lay_stick(self.image, self.stick)
        self.assertEqual(self.read(self.stick), b"sealed")


if __name__ == "__main__":
    unittest.main()
