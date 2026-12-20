# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The ends of a rustc-test run (userland/nonos_rustc/drive/runner.rs, ADR
0006, run page) other than pass or fail, with the runner runner_build.py
builds: an unpack or a Config that fails still removes the run and exits 2,
a run that cannot be removed exits 2 with the reason, and the removal never
follows a link out of the run."""

import os
import tempfile
import unittest
from pathlib import Path

from nonos_rustc.runner_build import Harness


class Ends(Harness, unittest.TestCase):
    def test_an_unpack_that_fails_removes_the_run(self):
        with tempfile.TemporaryDirectory() as parent:
            rc, out = self.run_in(parent, unpack=1)
            self.assertEqual((rc, out), (2, "rustc-test: the carried files were not written: the pack does not read\n"))
            self.assertEqual(os.listdir(parent), [])

    def test_a_config_that_fails_removes_the_run(self):
        with tempfile.TemporaryDirectory() as parent:
            rc, out = self.run_in(parent, config=1)
            self.assertEqual((rc, out), (2, "rustc-test: no toolchain\n"))
            self.assertEqual(os.listdir(parent), [])

    def test_a_run_that_is_not_removed_exits_2(self):
        with tempfile.TemporaryDirectory() as parent:
            moved = str(Path(parent) / "moved")
            rc, out = self.run_in(parent, work=str(Path(parent) / "run"), move=moved)
            self.assertEqual(rc, 2, out)
            self.assertIn("SUMMARY total 2 pass 2 fail 0", out)
            self.assertIn(f"rustc-test: the run directory was not removed: {parent}/run: list: No such file", out)
            self.assertEqual(os.listdir(parent), ["moved"])

    def test_the_removal_never_follows_a_link(self):
        with tempfile.TemporaryDirectory() as parent, tempfile.TemporaryDirectory() as outside:
            (Path(outside) / "keep").write_text("kept\n")
            rc, out = self.run_in(parent, link=outside)
            self.assertEqual(rc, 0, out)
            self.assertEqual(os.listdir(parent), [])
            self.assertEqual(os.listdir(outside), ["keep"])


if __name__ == "__main__":
    unittest.main()
