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

from nonos_llvm.drop_build import build_drop
from nonos_llvm.runner_build import Harness


class Ends(Harness, unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        super().setUpClass()
        cls.drop = build_drop(cls.tmp.name)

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

    def dropped(self, at, **fake):
        """A run with out/link, FAKE_DROP=at: its code, records and drops."""
        with tempfile.TemporaryDirectory() as parent, tempfile.TemporaryDirectory() as outside:
            log = Path(outside) / "dropped"
            rc, out = self.run_in(parent, preload=self.drop, link=outside, drop=at, dropped=log, **fake)
            left = os.listdir(parent)
            return rc, out, left, log.read_text() if log.exists() else ""

    def test_an_entry_dropped_while_the_run_goes_is_gone(self):
        # The store may drop a link of an ended child between the listing and
        # the lstat, or between the lstat and the unlink: ENOENT is it gone,
        # and the same of a folder before its listing or its rmdir.
        for at, entry in (("lstat", "out/link"), ("unlink", "out/link"), ("opendir", "work"), ("rmdir", "work")):
            with self.subTest(at=at):
                rc, out, left, log = self.dropped(at)
                self.assertEqual((rc, left), (0, []), out)
                self.assertRegex(log, rf"^{at} /.*/run/tool/{entry}\n$")

    def test_a_name_listed_and_never_found_exits_2(self):
        rc, out, left, _ = self.dropped("ghost")
        self.assertEqual((rc, left), (2, ["run"]), out)
        self.assertIn("the run directory was not removed", out)

    def test_an_entry_that_is_not_removed_exits_2_with_its_reason(self):
        for refused in ("refuse-unlink", "refuse-rmdir"):
            with self.subTest(refused=refused):
                rc, out, left, _ = self.dropped(refused)
                self.assertEqual((rc, left), (2, ["run"]), out)
                self.assertIn("Operation not permitted", out)

    def test_a_run_gone_before_its_own_rmdir_exits_2(self):
        rc, out, left, _ = self.dropped("lose-run")
        self.assertEqual((rc, left), (2, ["run.lost"]), out)
        self.assertIn("No such file", out)

    def test_a_run_deeper_than_a_descriptor_limit_is_removed(self):
        with tempfile.TemporaryDirectory() as parent:
            rc, out = self.run_in(parent, deep=1)
            self.assertEqual(rc, 0, out)
            self.assertEqual(os.listdir(parent), [])


if __name__ == "__main__":
    unittest.main()
