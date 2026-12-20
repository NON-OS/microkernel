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
"""The image sums pass REL-5 only when both name exactly the two files the
seal sums and both hold: a sums file that leaves the image out would pass
`sha256sum -c` without checking it. Each test lays out what the seal leaves."""

import os
import subprocess
import sys
import tempfile
import unittest
from types import SimpleNamespace

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "nonos-ci"))

from release_procedure import checks_image  # noqa: E402
from release_procedure.shell import Ctx  # noqa: E402
from release_procedure.step import FAILED, PASSED  # noqa: E402


class ImageSums(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.d = self.tmp.name
        for name in checks_image.SUMMED:
            with open(os.path.join(self.d, name), "wb") as f:
                f.write(name.encode())
        self.out = os.path.join(self.d, "run")
        os.mkdir(self.out)

    def tearDown(self):
        self.tmp.cleanup()

    def seal(self, *names):
        for (sums, tool) in checks_image.SUMS:
            subprocess.run(f"{tool} {' '.join(names)} > {sums}", shell=True, cwd=self.d, check=True)

    def verdict(self, image="nonos.img"):
        ctx = Ctx(self.d, self.out, SimpleNamespace(image=os.path.join(self.d, image)))
        return checks_image.sums(ctx).verdict

    def test_sums_over_both_sealed_files_pass(self):
        self.seal("nonos.img", "nonos.iso")
        self.assertEqual(self.verdict(), PASSED)

    def test_sums_that_leave_the_image_out_fail(self):
        self.seal("nonos.iso")
        self.assertEqual(self.verdict(), FAILED)

    def test_a_changed_image_fails(self):
        self.seal("nonos.img", "nonos.iso")
        with open(os.path.join(self.d, "nonos.img"), "ab") as f:
            f.write(b"x")
        self.assertEqual(self.verdict(), FAILED)

    def test_an_image_the_seal_does_not_sum_fails(self):
        self.seal("nonos.img", "nonos.iso")
        self.assertEqual(self.verdict("other.img"), FAILED)


if __name__ == "__main__":
    unittest.main()
