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

"""The stage boot of ADR 0004 in the plan, and what the guard refuses of it;
nothing builds or boots."""

import contextlib
import io
import os
import re
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_selftest import boots, check, guard  # noqa: E402
from nonos_selftest.__main__ import main  # noqa: E402


def flag(cmd, name):
    return cmd[cmd.index(name) + 1]


class StagePlan(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.root = d.name
        self.tree = os.path.join(self.root, boots.TREE)
        (self.b,) = boots.plan(["stage"], self.root, "o")

    def test_it_is_asked_for_by_name_alone(self):
        self.assertNotIn("stage", [b.name for b in boots.plan(None, self.root, "o")])
        self.assertIn("stage", boots.CHOICES)
        with self.assertRaises(SystemExit), contextlib.redirect_stderr(io.StringIO()):
            main(["--only", "stage-bench", "--dry-run"])

    def test_it_boots_the_stage_image_of_the_copy_on_four_cpus_and_4_gib_alone(self):
        c = self.b.cmd
        self.assertEqual(c[:4], ["nix", "run", ".#qemu", "--"])
        self.assertEqual(flag(c, "--image"), os.path.join(self.tree, "target/stage/selftest-dev/nonos.img"))
        self.assertGreaterEqual(int(flag(c, "--smp")), 2)
        self.assertEqual(flag(c, "--smp"), "4")
        self.assertEqual(flag(c, "--mem"), "4G")
        self.assertEqual(flag(c, "--net"), "isolated")
        self.assertEqual(flag(c, "--serial"), self.b.log)
        self.assertEqual(os.path.basename(self.b.log), "stage.log")

    def test_the_capsule_image_is_not_the_stage_one_in_either_order(self):
        from nonos_dev_image.features import STAGE_OUT
        for only in (["capsule", "stage"], ["stage", "capsule"]):
            got = {b.name: flag(b.cmd, "--image") for b in boots.plan(only, self.root, "o")}
            self.assertEqual(got["capsule"], os.path.join(self.root, boots.DEV_IMAGE))
            self.assertEqual(got["stage"], os.path.join(self.tree, STAGE_OUT, "selftest-dev/nonos.img"))
            self.assertNotEqual(os.path.dirname(got["stage"]), os.path.dirname(got["capsule"]))

    def test_its_image_is_sealed_with_the_stage_features_first(self):
        self.assertEqual(self.b.build, ["python3", "tools/nonos-dev-image", "--profile", "selftest", "--stage"])
        self.assertEqual((self.b.cwd, self.b.env), (self.root, {}))
        self.assertIsNone(guard.refusal([self.b], self.root, built=True))

    def test_it_waits_for_the_final_line_of_the_stage_reaper(self):
        ends = lambda log: all(re.search(p, log) for p in self.b.until)
        fault = "[ATTACK-FAULT] capsule pid 40\n"
        kill = "[ATTACK-NOTE] stage-broker-kill: killing installer pid 33 mid-stage\n"
        self.assertFalse(ends(fault + kill), "the note before the kill is no end")
        self.assertFalse(ends(kill + "[ATTACK] stage-broker-kill refused: installer pid 33 killed\n"))
        self.assertTrue(ends(fault + kill + "[ATTACK] stage-broker-kill refused: installer pid 33 killed\n"))
        self.assertGreater(self.b.settle, 0)

    def test_a_reaper_that_tried_nothing_after_its_wait_still_ends_the_boot(self):
        reap = open(os.path.join(ROOT, "userland/capsule_stage_reaper/src/reap.rs")).read()
        self.assertIn('"[ATTACK-NOTE] stage-broker-kill: no installer within ",', reap)
        for note in ("no installer within 60 s, nothing was tried", "MkKill refused, errno 1",
                     "the other stage tests never ended, nothing was tried"):
            log = f"[ATTACK-FAULT] capsule pid 40\n[ATTACK-NOTE] stage-broker-kill: {note}\n"
            self.assertTrue(all(re.search(p, log) for p in self.b.until), note)

    def test_the_checker_judges_its_log_as_capsule_and_stage_each_once(self):
        (cap,) = boots.plan(["capsule"], self.root, "o")
        args = check.args([cap, self.b])
        self.assertEqual(args, ["--log", cap.log, "--log", self.b.log, "--boot", "capsule", "--boot", "stage"])
        self.assertEqual(check.args([self.b])[-4:], ["--boot", "capsule", "--boot", "stage"])

    def test_a_build_that_left_no_log_directory_is_judged_a_fail(self):
        with tempfile.TemporaryDirectory() as d:
            out = os.path.join(d, "never", "made")
            (b,) = boots.plan(["stage"], self.root, out)
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                rc = check.judge([b], out, False)
            self.assertNotEqual(rc, 0)
            self.assertTrue(os.path.exists(os.path.join(out, "report.txt")))


if __name__ == "__main__":
    unittest.main()
