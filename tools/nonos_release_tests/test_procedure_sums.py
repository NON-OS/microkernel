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
`sha256sum -c` without checking it, and a release image only when the release
key holder signed IMAGE-SHA256SUMS. Each test lays out what the seal leaves,
signed with throwaway keys."""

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
    @classmethod
    def setUpClass(cls):
        cls.keys = tempfile.TemporaryDirectory()
        for name in ("release", "other"):
            subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", name,
                            "-f", os.path.join(cls.keys.name, name)], check=True)

    @classmethod
    def tearDownClass(cls):
        cls.keys.cleanup()

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.d = self.tmp.name
        # The checkout's signers file, naming the release key for images.
        os.mkdir(os.path.join(self.d, "nonos-ci"))
        with open(os.path.join(self.keys.name, "release.pub")) as f:
            kind, pub = f.read().split()[:2]
        with open(os.path.join(self.d, "nonos-ci", "release-allowed-signers"), "w") as f:
            f.write(f'release@nonos namespaces="git,nonos-receipt,nonos-image" {kind} {pub}\n')
        for name in checks_image.SUMMED:
            with open(os.path.join(self.d, name), "wb") as f:
                f.write(name.encode())
        self.out = os.path.join(self.d, "run")
        os.mkdir(self.out)

    def tearDown(self):
        self.tmp.cleanup()

    def seal(self, *names, key="release"):
        for (sums, tool) in checks_image.SUMS:
            subprocess.run(f"{tool} {' '.join(names)} > {sums}", shell=True, cwd=self.d, check=True)
        if key:
            subprocess.run(["ssh-keygen", "-Y", "sign", "-q", "-f", os.path.join(self.keys.name, key),
                            "-n", "nonos-image", os.path.join(self.d, "IMAGE-SHA256SUMS")],
                           check=True, capture_output=True)

    def verdict(self, image="nonos.img", dev_image=False):
        ctx = Ctx(self.d, self.out, SimpleNamespace(image=os.path.join(self.d, image), dev_image=dev_image))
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

    def test_unsigned_sums_or_sums_another_key_signed_fail_a_release(self):
        self.seal("nonos.img", "nonos.iso", key=None)
        self.assertEqual(self.verdict(), FAILED)
        self.seal("nonos.img", "nonos.iso", key="other")
        self.assertEqual(self.verdict(), FAILED)

    def test_a_development_image_is_asked_for_no_signature(self):
        self.seal("nonos.img", "nonos.iso", key=None)
        self.assertEqual(self.verdict(dev_image=True), PASSED)
        with open(os.path.join(self.d, "nonos.img"), "ab") as f:
            f.write(b"x")
        self.assertEqual(self.verdict(dev_image=True), FAILED)


if __name__ == "__main__":
    unittest.main()
