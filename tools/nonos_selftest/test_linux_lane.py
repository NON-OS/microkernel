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

"""The Linux lane: its build ahead of its boot, each under its own bound, and
the boot ended with why once it can no longer show its attacks. Nothing here
boots; the commands are stand-ins."""

import io
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_selftest import boots, guard, linux_lane, run  # noqa: E402


class Clock:
    def __init__(self):
        self.t = 0.0

    def __call__(self):
        return self.t


def py(body):
    return [sys.executable, "-c", body]


class Lane(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.root = d.name
        (self.lane,) = boots.plan(["linux"], self.root, "o")

    def test_the_build_makes_what_the_boot_needs_with_the_same_variables(self):
        b = self.lane
        self.assertEqual(b.build[0], "make")
        self.assertIn("nonos-mk-run-serial-log-image", b.build)
        self.assertIn("nonos-mk-run-serial-log-boot", b.cmd)
        for v in linux_lane.VARS:
            self.assertIn(v, b.build)
            self.assertIn(v, b.cmd)

    def test_a_build_outside_the_copy_is_refused(self):
        here = self.lane._replace(cmd=["true"], cwd=self.root)
        self.assertIn("would run make", guard.refusal([here], self.root, True))

    def run_lane(self, build, boot, build_bound=5):
        log = os.path.join(self.root, "linux.log")
        b = self.lane._replace(cmd=py(boot), build=py(build), cwd=self.root, env={}, log=log,
                               until=["seen"], settle=0, fail=None)
        with redirect_stdout(io.StringIO()) as out:
            how = run.boot(b, 5, False, build_bound)
        return how, out.getvalue()

    def test_the_boot_runs_after_its_build_and_each_says_its_seconds(self):
        how, out = self.run_lane("pass", f"open({os.path.join(self.root, 'linux.log')!r},'w').write('seen'); import time; time.sleep(30)")
        self.assertEqual(how, "seen")
        self.assertIn("selftest: linux build: exited 0 after", out)
        self.assertIn("selftest: linux: seen after", out)

    def test_a_failed_build_never_boots(self):
        how, out = self.run_lane("raise SystemExit(2)", "raise SystemExit(0)")
        self.assertEqual(how, "build exited 2")
        self.assertNotIn("selftest: linux: ", out)

    def test_the_builds_bound_is_its_own(self):
        how, out = self.run_lane("import time; time.sleep(30)", "pass", build_bound=0.5)
        self.assertEqual(how, "not run: linux build reached its bound of 0.5 s")
        self.assertNotIn("selftest: linux: ", out)

    def test_no_build_asked_boots_at_once(self):
        how, out = self.run_lane("raise SystemExit(2)", "raise SystemExit(0)", build_bound=None)
        self.assertEqual(how, "exited 0")
        self.assertNotIn("linux build", out)


class Stalled(unittest.TestCase):
    def setUp(self):
        self.clock = Clock()
        self.s = linux_lane.Stalled(self.clock)

    def at(self, t, body):
        self.clock.t = t
        return self.s(body)

    def test_a_panic_ends_it_at_once(self):
        self.assertIn("panicked", self.at(0, "boot\nKERNEL PANIC at x\n"))

    def test_no_attack_line_long_after_the_first_serial_line(self):
        self.assertIsNone(self.at(0, ""))
        self.assertIsNone(self.at(10, "uefi\n"))
        self.assertIsNone(self.at(10 + linux_lane.BEFORE_FIRST - 1, "uefi\ndesk\n"))
        why = self.at(10 + linux_lane.BEFORE_FIRST, "uefi\ndesk\n")
        self.assertIn("no [ATTACK] linux- line", why)
        self.assertIn("'desk'", why)

    def test_attacks_that_keep_coming_are_left_alone_and_a_stop_after_them_is_named(self):
        a = "[ATTACK] linux-raw-syscall refused: native x, errno 38\n"
        self.assertIsNone(self.at(0, "uefi\n"))
        self.assertIsNone(self.at(1000, "uefi\n" + a))
        self.assertIsNone(self.at(1000 + linux_lane.BETWEEN - 1, "uefi\n" + a + "fs\n"))
        why = self.at(1000 + linux_lane.BETWEEN, "uefi\n" + a + "fs\n")
        self.assertIn("stalled", why)
        self.assertIn("linux-raw-syscall", why)


if __name__ == "__main__":
    unittest.main()
