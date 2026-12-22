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

"""What the guard refuses of the stage boot, and when the stage boot is
taken as stalled; nothing builds or boots."""

import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_selftest import boots, guard, stage_lane  # noqa: E402


def flag(cmd, name):
    return cmd[cmd.index(name) + 1]


class StageGuard(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.root = d.name
        self.tree = os.path.join(self.root, boots.TREE)
        (self.b,) = boots.plan(["stage"], self.root, "o")

    def test_an_image_outside_the_copy_is_refused(self):
        for image in (os.path.join(self.root, "target/stage/selftest-dev/nonos.img"), "target/stage/nonos.img"):
            cmd = [image if w == flag(self.b.cmd, "--image") else w for w in self.b.cmd]
            self.assertIn("the copy did not seal", guard.refusal([self.b._replace(cmd=cmd)], self.root, True))

    def test_a_build_that_is_not_the_seal_of_the_copy_is_refused(self):
        make = self.b._replace(build=["make", "nonos-mk-from-config", "NONOS_STAGE_TESTS=1"])
        self.assertIn("would run make", guard.refusal([make], self.root, True))
        other = self.b._replace(build=["bash", "nonos-ci/scratch-trust-bootstrap.sh"])
        self.assertIn("neither make in the copy nor its seal", guard.refusal([other], self.root, True))

    def test_no_build_needs_the_stage_image(self):
        self.assertIn("no stage image", guard.refusal([self.b], self.root, built=False))
        image = flag(self.b.cmd, "--image")
        os.makedirs(os.path.dirname(image))
        open(image, "w").close()
        self.assertIsNone(guard.refusal([self.b], self.root, built=False))


class StageStalled(unittest.TestCase):
    def test_it_ends_a_boot_that_stopped_moving_and_not_one_that_idles(self):
        now = [0.0]
        s = stage_lane.Stalled(clock=lambda: now[0])
        body = "boot\n[ATTACK-START] capsule pid 40\n[ATTACK] cap-escape refused: x EPERM\n"
        self.assertIsNone(s(body))
        now[0] = stage_lane.BETWEEN - 1
        body += "[STAGE] idle free=9000 low=9000 entries=0 lost=0\n"
        self.assertIsNone(s(body))
        now[0] = stage_lane.BETWEEN
        self.assertIn("stalled", why := s(body))
        self.assertIn("the last line of the serial log", why)
        s = stage_lane.Stalled(clock=lambda: now[0])
        now[0] = 0.0
        s("[ATTACK-START] capsule pid 40\n")
        now[0] = stage_lane.BETWEEN - 1
        self.assertIsNone(s("[ATTACK-START] capsule pid 40\nNONOS spawn proof PASS stage kill: ok\n"))

    def test_it_ends_a_boot_whose_attack_capsule_never_starts(self):
        now = [0.0]
        s = stage_lane.Stalled(clock=lambda: now[0])
        self.assertIsNone(s("boot\n"))
        now[0] = stage_lane.BEFORE_START
        self.assertIn("no [ATTACK-START]", s("boot\n"))


if __name__ == "__main__":
    unittest.main()
