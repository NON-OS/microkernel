# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The ends of a cc-test run (userland/nonos_llvm/cc/runner.c, ADR 0006, run
page) other than pass or fail, with the runners runner_build.py builds: a
pack that does not unpack still removes the run and exits 2, a run that
cannot be removed exits 2 with the reason, the removal never follows a link
out of the run, and no depth of the run stops the removal."""

import os
import tempfile
import unittest
from pathlib import Path

from nonos_llvm.runner_build import Harness


class Ends(Harness, unittest.TestCase):
    def test_a_pack_that_does_not_unpack_removes_the_run(self):
        with tempfile.TemporaryDirectory() as parent:
            rc, out = self.run_in(parent, exe=self.broken)
            self.assertEqual((rc, out), (2, "cc-test: the carried files were not written: Invalid argument\n"))
            self.assertEqual(os.listdir(parent), [])

    def test_a_run_that_is_not_removed_exits_2(self):
        with tempfile.TemporaryDirectory() as parent:
            moved = str(Path(parent) / "moved")
            rc, out = self.run_in(parent, work=str(Path(parent) / "run"), move=moved)
            self.assertEqual(rc, 2, out)
            self.assertIn("SUMMARY total 2 pass 2 fail 0", out)
            self.assertTrue(out.endswith("cc-test: the run directory was not removed: No such file or directory\n"), out)
            self.assertEqual(os.listdir(parent), ["moved"])

    def test_the_removal_never_follows_a_link(self):
        with tempfile.TemporaryDirectory() as parent, tempfile.TemporaryDirectory() as outside:
            (Path(outside) / "keep").write_text("kept\n")
            rc, out = self.run_in(parent, link=outside)
            self.assertEqual(rc, 0, out)
            self.assertEqual(os.listdir(parent), [])
            self.assertEqual(os.listdir(outside), ["keep"])

    def test_a_run_deeper_than_a_descriptor_limit_is_removed(self):
        with tempfile.TemporaryDirectory() as parent:
            rc, out = self.run_in(parent, deep=1)
            self.assertEqual(rc, 0, out)
            self.assertEqual(os.listdir(parent), [])


if __name__ == "__main__":
    unittest.main()
