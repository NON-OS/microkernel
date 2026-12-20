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
"""The package drives' QEMU words; nothing here starts QEMU."""

import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_qemu import pkg_drive  # noqa: E402


def image(d, name, role, magic=b"NONOSPKD"):
    p = os.path.join(d, name)
    with open(p, "wb") as f:
        f.write(magic + (1).to_bytes(4, "little") + role.to_bytes(4, "little") + bytes(4080))
    return p


class PkgDrive(unittest.TestCase):
    def setUp(self):
        t = tempfile.TemporaryDirectory()
        self.addCleanup(t.cleanup)
        self.d = t.name

    def test_none_given_adds_nothing(self):
        self.assertEqual(pkg_drive.args(), [])

    def test_each_drive_is_read_only_on_its_own_device(self):
        words = pkg_drive.args(image(self.d, "p.img", 1), image(self.d, "m.img", 2))
        self.assertEqual(len(words), 8)
        drives = [w for w in words if w.startswith("file=")]
        self.assertTrue(all("readonly=on" in w and "format=raw" in w for w in drives))
        self.assertIn("virtio-blk-pci,drive=lane-pkg-packages,serial=NONOS-PACKAGES", words)
        self.assertIn("virtio-blk-pci,drive=lane-pkg-models,serial=NONOS-MODELS", words)

    def test_a_wrong_role_a_foreign_file_or_none_is_refused(self):
        with self.assertRaisesRegex(SystemExit, "role 2, not a packages drive"):
            pkg_drive.args(image(self.d, "m.img", 2))
        with self.assertRaisesRegex(SystemExit, "not a package drive"):
            pkg_drive.args(models=image(self.d, "x.img", 2, magic=b"NOTADRIV"))
        with self.assertRaisesRegex(SystemExit, "no such file"):
            pkg_drive.args(os.path.join(self.d, "gone.img"))


    def test_a_drive_brings_an_iommu_unless_one_was_asked_for(self):
        self.assertIsNone(pkg_drive.iommu())
        self.assertEqual(pkg_drive.iommu(packages="p.img"), "intel")
        self.assertEqual(pkg_drive.iommu(models="m.img"), "intel")
        self.assertEqual(pkg_drive.iommu("p.img", asked="amd"), "amd")
        self.assertEqual(pkg_drive.iommu(asked="amd"), "amd")

    def test_the_local_test_chain_brings_an_iommu_for_its_network_card(self):
        self.assertEqual(pkg_drive.iommu(dev_chain=8545), "intel")
        self.assertEqual(pkg_drive.iommu(dev_chain=8545, asked="amd"), "amd")
        self.assertIsNone(pkg_drive.iommu(dev_chain=None))

    def test_the_drive_device_goes_through_the_iommu(self):
        from nonos_qemu import iommu
        words = ["-machine", "q35", *pkg_drive.args(image(self.d, "p.img", 1))]
        out = iommu.apply(words, pkg_drive.iommu(packages="p.img"))
        self.assertIn("intel-iommu,intremap=on,caching-mode=on", out)
        self.assertIn("virtio-blk-pci,disable-legacy=on,iommu_platform=on,drive=lane-pkg-packages,"
                      "serial=NONOS-PACKAGES", out)


if __name__ == "__main__":
    unittest.main()
