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


"""The plan, and what is refused before anything runs; nothing boots."""

import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_selftest import boots, build, guard  # noqa: E402


class Plan(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.root = d.name
        self.tree = os.path.join(self.root, boots.TREE)

    def test_every_boot_writes_its_own_log_under_out(self):
        p = boots.plan(None, self.root, "target/selftest")
        self.assertEqual([b.name for b in p], list(boots.NAMES))
        self.assertEqual({os.path.dirname(b.log) for b in p}, {os.path.join(self.root, "target/selftest")})
        self.assertTrue(all(b.log in " ".join(b.cmd) for b in p), "each command is told its log")

    def test_every_make_boot_runs_in_the_copy_with_its_key(self):
        for b in boots.plan(None, self.root, "o"):
            if b.cmd[0] == "make":
                self.assertEqual(b.cwd, self.tree)
                self.assertEqual(b.env["NONOS_SIGNING_KEY"], os.path.join(self.tree, ".keys/signing_key_v1.bin"))
        self.assertIsNone(guard.refusal(boots.plan(None, self.root, "o"), self.root, built=True))

    def test_the_attest_lane_takes_the_flakes_capsule_set(self):
        (a,) = boots.plan(["attest"], self.root, "o")
        self.assertEqual(a.cmd[0], "make")
        self.assertIn("NONOS_CAPSULE_BINS:=$(shell nix build .#capsules-dev --no-link --print-out-paths)", a.cmd)

    def test_the_attest_image_is_built_before_its_boot_with_the_boots_variables(self):
        (a,) = boots.plan(["attest"], self.root, "o")
        self.assertEqual([part[:3] for part in a.build],
                         [["make", "--no-print-directory", t] for t in boots.ATTEST_PARTS])
        self.assertEqual(boots.ATTEST_PARTS[-1], "nonos-mk-attest-refusal-image", "the last part is the whole image")
        for part in a.build:
            self.assertEqual(part[3:], [w for w in a.cmd[3:] if "_LOG=" not in w and not w.startswith("QEMU_")])

    def test_the_attest_parts_are_its_goals_heaviest_first(self):
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../mk/25-attest-refusal.mk")) as f:
            mk = f.read()
        self.assertEqual(boots.ATTEST_PARTS, ("nonos-mk-attest-refusal-variants", "nonos-mk-attest-refusal-test",
                                              "nonos-mk-attest-refusal-image"))
        for t in boots.ATTEST_PARTS:
            self.assertIn(f"\n{t}:", mk, t)

    def test_the_attest_lane_boots_an_esp_of_its_own(self):
        (a,) = boots.plan(["attest"], self.root, "o")
        (lx,) = boots.plan(["linux"], self.root, "o")
        self.assertIn(boots.ATTEST_ESP, a.cmd)
        self.assertTrue(all(boots.ATTEST_ESP in part for part in a.build))
        self.assertFalse(any(w.startswith("ESP_DIR=") for w in lx.cmd + lx.build), "the Linux lane keeps the shared one")
        self.assertNotEqual(boots.ATTEST_ESP, "ESP_DIR=target/esp")

    def test_every_make_lane_builds_a_test_image(self):
        for b in boots.plan(None, self.root, "o"):
            if b.cmd[0] == "make":
                self.assertIn("NONOS_TEST_IMAGE=1", b.cmd, b.name)

    def test_a_boot_that_would_use_the_checkouts_keys_is_refused(self):
        (a,) = boots.plan(["attest"], self.root, "o")
        here = a._replace(cwd=self.root)
        self.assertIn("would run make", guard.refusal([here], self.root, True))
        key = a._replace(env={"NONOS_SIGNING_KEY": os.path.join(self.root, ".keys/signing_key_v1.bin")})
        self.assertIn("outside the copy", guard.refusal([key], self.root, True))

    def test_no_build_needs_the_copys_keys_and_image(self):
        p = boots.plan(None, self.root, "o")
        self.assertIn("no throwaway keys", guard.refusal(p, self.root, built=False))
        os.makedirs(os.path.join(self.tree, ".keys"))
        open(os.path.join(self.tree, ".keys/signing_key_v1.bin"), "w").close()
        self.assertIn("no selftest image", guard.refusal(p, self.root, built=False))
        self.assertIsNone(guard.refusal(p[1:], self.root, built=False))

    def test_the_build_and_the_options(self):
        self.assertIn("selftest", build.prepare(["capsule", "attest"]))
        self.assertIn("--keys-only", build.prepare(["attest", "linux"]))
        (c,) = boots.plan(["capsule"], self.root, "o", iommu=True)
        self.assertEqual(c.cmd[-2:], ["--lane", "iommu=intel"])
        self.assertIn("--smp", c.cmd)

    def test_the_linux_boot_reaches_nothing_past_the_host(self):
        (b,) = boots.plan(["linux"], self.root, "o")
        self.assertIn("QEMU_NET_MODE=isolated", b.cmd)
        self.assertFalse(any(a.startswith("QEMU_NET_MODE") for a in b.build), "the build is the boot's image")

    def test_the_capsule_boot_reaches_nothing_past_the_host(self):
        (c,) = boots.plan(["capsule"], self.root, "o")
        self.assertEqual(c.cmd[c.cmd.index("--net") + 1], "isolated")


if __name__ == "__main__":
    unittest.main()
