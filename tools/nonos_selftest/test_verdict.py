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


"""The verdict's exit codes, and a tool that cannot start; nothing boots."""

import contextlib
import io
import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_selftest import boots, run  # noqa: E402


class Verdict(unittest.TestCase):
    def test_the_exit_codes(self):
        self.assertEqual(run.verdict([("build", "exited 0"), ("a", "seen"), ("b", "exited 0")], 0, ["a", "b"]), 0)
        self.assertEqual(run.verdict([("a", "seen")], 1, ["a"]), 1, "the checker failed")
        self.assertEqual(run.verdict([("a", "bound")], 0, ["a"]), 1, "a boot did not finish")
        self.assertEqual(run.verdict([("a", "exited 2")], 0, ["a"]), 1)
        self.assertEqual(run.verdict([("build", "build exited 1")], 0, ["a"]), 2)
        self.assertEqual(run.verdict([("a", "cannot start nix: x")], 1, ["a"]), 2)
        self.assertEqual(run.verdict([("a", "seen")], 2, ["a"]), 2, "the checker could not read a log")

    def test_a_lane_not_run_is_neither_a_pass_nor_a_fail(self):
        gone = "not run: attest build 2 of 3 reached its bound of 7200 s"
        with contextlib.redirect_stdout(io.StringIO()) as out:
            self.assertEqual(run.verdict([("capsule", "seen"), ("attest", gone)], 0, ["capsule", "attest"]), 3)
            self.assertEqual(run.verdict([("attest", gone)], 0, ["attest"]), 3)
            self.assertEqual(run.verdict([("build", "not run: the build reached its bound of 9 s")], 0, ["a"]), 3)
            self.assertEqual(run.verdict([("capsule", "bound"), ("attest", gone)], 0, ["capsule", "attest"]), 1,
                             "a boot that did not finish fails the run beside a lane not run")
            self.assertEqual(run.verdict([("capsule", "seen"), ("attest", gone)], 1, ["capsule", "attest"]), 1)
            self.assertEqual(run.verdict([("attest", gone)], 0, ["attest", "linux"]), 1, "linux has no result")
            self.assertEqual(run.verdict([("stage", "bound"), ("attest", "seen")], 0, ["attest"]), 1,
                             "a boot past the plan that did not finish still fails the run")
        self.assertIn(f"selftest: attest: {gone}", out.getvalue())

    def test_a_build_in_parts_stops_at_the_part_that_runs_out(self):
        d = tempfile.mkdtemp()
        done = os.path.join(d, "done")
        py = sys.executable
        parts = ([py, "-c", "pass"], [py, "-c", "import time; time.sleep(30)"],
                 [py, "-c", f"open({done!r}, 'w')"])
        b = boots.Boot("x", [py, "-c", f"open({done!r}, 'w')"], os.path.join(d, "x.log"), [], 0, d, {}, build=parts)
        with contextlib.redirect_stdout(io.StringIO()) as out:
            how = run.boot(b, 5, False, 0.5)
        self.assertEqual(how, "not run: x build 2 of 3 reached its bound of 0.5 s")
        self.assertIn("selftest: x build 1 of 3: exited 0", out.getvalue())
        self.assertFalse(os.path.exists(done), "neither the last part nor the boot ran")
        with contextlib.redirect_stdout(io.StringIO()):
            failed = run.boot(b._replace(build=parts[:1] + ([py, "-c", "raise SystemExit(4)"],)), 5, False, 5)
        self.assertEqual(failed, "build exited 4")

    def test_the_checker_judges_only_the_lanes_that_booted(self):
        plan = boots.plan(["capsule", "attest", "linux"], "/r", "o")
        results = [("build", "exited 0"), ("capsule", "seen"), ("attest", "not run: attest build 1 of 3 reached"),
                   ("linux", "bound")]
        self.assertEqual([b.name for b in run.booted(plan, results)], ["capsule", "linux"])
        self.assertEqual(run.booted(plan, results[:2]), plan, "a lane with no result yet is still judged")

    def test_a_copy_build_that_runs_out_is_not_run(self):
        with contextlib.redirect_stdout(io.StringIO()):
            how = run.prepare([sys.executable, "-c", "import time; time.sleep(30)"], 0.5, False)
        self.assertEqual(how, "not run: the build reached its bound of 0.5 s")

    def test_a_planned_boot_with_no_result_fails_the_run(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.assertEqual(run.verdict([("capsule", "seen")], 0, ["capsule", "attest"]), 1)
            self.assertEqual(run.verdict([("build", "exited 0")], 0, ["capsule"]), 1)
            self.assertEqual(run.verdict([], 0, []), 1, "a plan of no boot passes nothing")
            self.assertEqual(run.verdict([("capsule", "seen"), ("attest", "seen")], 0, ["capsule", "attest"]), 0)
        self.assertIn("selftest: attest: did not run", out.getvalue())

    def test_a_tool_that_cannot_start_is_said_not_raised(self):
        d = tempfile.mkdtemp()
        tool = os.path.join(d, "not-executable")
        open(tool, "w").close()
        for cmd in (["/no/such/tool"], [tool]):
            b = boots.Boot("x", cmd, os.path.join(d, "x.log"), [], 0, d, {})
            self.assertTrue(run.boot(b, 5, False).startswith("cannot start"), cmd)
        self.assertTrue(run.prepare(["/no/such/tool"], 5, False).startswith("build cannot start"))


if __name__ == "__main__":
    unittest.main()
