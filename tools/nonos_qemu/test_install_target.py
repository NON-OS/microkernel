# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""--install-target takes an optional size in GiB, so a target can hold a
tools partition. A bare flag keeps the 8 GiB disk the hardware matrix and
the docs use. Nothing here starts QEMU."""

import contextlib
import io
import os
import re
import sys
import tempfile
import unittest
import unittest.mock

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_qemu import __main__ as launcher, install_target, machine, pkg_drive  # noqa: E402


def parsed(*argv):
    with unittest.mock.patch.object(sys, "argv", ["nonos-qemu", *argv]):
        return launcher.args()


def refused(*argv):
    with contextlib.redirect_stderr(io.StringIO()) as err:
        with unittest.TestCase().assertRaises(SystemExit):
            parsed(*argv)
    return err.getvalue()


class InstallTarget(unittest.TestCase):
    def test_bare_flag_is_the_default_size(self):
        self.assertEqual(parsed("--install-target").install_target, machine.INSTALL_TARGET_GB)

    def test_absent_flag_attaches_no_target(self):
        self.assertIsNone(parsed().install_target)

    def test_size_in_gib_is_taken(self):
        self.assertEqual(parsed("--install-target", "16").install_target, 16)

    def test_size_below_the_smallest_install_is_refused(self):
        self.assertIn("2 GiB is outside 3..2048", refused("--install-target", "2"))

    def test_size_above_the_ceiling_is_refused(self):
        self.assertIn("2049 GiB is outside", refused("--install-target", "2049"))

    def test_size_that_is_not_a_number_is_refused(self):
        self.assertIn("not a whole number of GiB: 8.5", refused("--install-target", "8.5"))


class TargetFile(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.path = os.path.join(self.dir.name, "install-target.img")

    def tearDown(self):
        self.dir.cleanup()

    def test_new_target_is_made_at_the_size_asked(self):
        self.assertIsNone(install_target.attach(self.path, 9))
        self.assertEqual(os.path.getsize(self.path), 9 << 30)

    def test_kept_target_of_the_same_size_is_used(self):
        install_target.attach(self.path, 9)
        self.assertIsNone(install_target.attach(self.path, 9))

    def test_kept_target_of_another_size_stops(self):
        install_target.attach(self.path, 8)
        stop = install_target.attach(self.path, 16)
        self.assertIn(f"{8 << 30} bytes, not 16 GiB", stop)
        self.assertEqual(os.path.getsize(self.path), 8 << 30, "the kept disk is left alone")


class TargetIommu(unittest.TestCase):
    """The boot disk takes the one storage controller the kernel admits
    without an IOMMU, so a target with none is never brought up."""

    def test_a_target_brings_an_iommu_unless_one_was_asked_for(self):
        self.assertEqual(pkg_drive.iommu(target=16), "intel")
        self.assertEqual(pkg_drive.iommu(target=16, asked="amd"), "amd")
        self.assertIsNone(pkg_drive.iommu(target=None))

    def test_the_launcher_hands_the_target_to_the_iommu_choice(self):
        with open(os.path.join(HERE, "x86.py")) as f:
            source = f.read()
        self.assertRegex(source, re.compile(r"unit = pkg_drive\.iommu\([^\n]*\n?[^\n]*a\.install_target\)"))


if __name__ == "__main__":
    unittest.main()
