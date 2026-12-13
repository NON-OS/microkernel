# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The run of cc-test (userland/nonos_llvm/cc/runner.c, ADR 0006, run page):
the runner as runner_build.py builds it. A run is made by one exclusive mkdir of mode
0700, a run directory already there ends it with exit 2 before anything is
written, every run that was made is removed at its end, pass or fail, and
resume is a usage error. The ends other than pass or fail are in
test_runner_ends.py."""

import os
import tempfile
import unittest
from pathlib import Path

from nonos_llvm.runner_build import Harness


class Runner(Harness, unittest.TestCase):
    def test_a_run_is_made_0700_and_removed_at_its_end(self):
        with tempfile.TemporaryDirectory() as parent:
            rc, out = self.run_in(parent)
            self.assertEqual(rc, 0, out)
            self.assertIn("PASS one: run mode 700\n", out)
            self.assertIn("SUMMARY total 2 pass 2 fail 0 crash 0 timeout 0 skip 0\n", out)
            self.assertEqual(os.listdir(parent), [])

    def test_a_failed_run_is_removed_too(self):
        with tempfile.TemporaryDirectory() as parent:
            rc, out = self.run_in(parent, work=str(Path(parent) / "run"), fail=1)
            self.assertEqual(rc, 1, out)
            self.assertIn("FAIL two: asked to fail\n", out)
            self.assertEqual(os.listdir(parent), [])

    def test_a_run_directory_already_there_is_never_used(self):
        with tempfile.TemporaryDirectory() as parent:
            os.mkdir(Path(parent) / "run")
            (Path(parent) / "run/at").write_text("3 1 0 0\n")
            rc, out = self.run_in(parent)
            self.assertEqual(rc, 2, out)
            self.assertEqual(out, "cc-test: the run directory was not made: File exists\n")
            self.assertEqual(os.listdir(Path(parent) / "run"), ["at"])

    def test_the_working_directory_is_the_run_with_no_variable(self):
        with tempfile.TemporaryDirectory() as parent:
            rc, out = self.run_in(parent, work=None)
            self.assertEqual((rc, out), (2, "cc-test: the run directory was not made: File exists\n"))
            self.assertEqual(os.listdir(parent), [])

    def test_a_run_has_no_parents_made(self):
        with tempfile.TemporaryDirectory() as parent:
            rc, out = self.run_in(parent, work="no/run")
            self.assertEqual(rc, 2, out)
            self.assertIn("not made: No such file or directory", out)
            self.assertEqual(os.listdir(parent), [])

    def test_resume_is_a_usage_error_that_makes_nothing(self):
        with tempfile.TemporaryDirectory() as parent:
            for words in (["resume"], ["7"], ["0", "1"], [""]):
                rc, out = self.run_in(parent, *words)
                self.assertEqual((rc, out), (2, "usage: cc-test [N], N below 2\n"), words)
            self.assertEqual(os.listdir(parent), [])

    def test_n_starts_a_fresh_run_at_step_n(self):
        with tempfile.TemporaryDirectory() as parent:
            rc, out = self.run_in(parent, "1")
            self.assertEqual(rc, 0, out)
            self.assertEqual(out.splitlines()[0], "RUN 1 two")
            self.assertIn("SUMMARY total 1 pass 1 fail 0", out)
            self.assertEqual(os.listdir(parent), [])


if __name__ == "__main__":
    unittest.main()
