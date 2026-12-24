# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Where rustc-test starts a program it built (userland/nonos_rustc/drive
steps.rs and run.rs, ADR 0006, side child page): run step k in
<run>/child/<k>, made for it with an empty out/ and a copy of the files the
step names, the image read from under <run>/tool. The program sees nothing
of the tool; a child directory already there fails the step; a file the
step names that the tool does not hold fails it too. The runner is
steps_build.py."""

import os
import subprocess
import tempfile
import unittest
from pathlib import Path

from nonos_rustc.steps_build import build


class Children(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.tmp.cleanup)
        cls.exe = build(Path(cls.tmp.name))

    def run_in(self, **fake):
        with tempfile.TemporaryDirectory() as parent:
            env = {"PATH": os.environ.get("PATH", ""), "RUSTC_TEST_WORK": str(Path(parent) / "run"), "LC_ALL": "C"}
            env.update({f"FAKE_{k.upper()}": "1" for k in fake})
            ran = subprocess.run([str(self.exe)], cwd=parent, env=env, capture_output=True, text=True)
            self.assertEqual(os.listdir(parent), [], "the run was not removed")
        return ran.returncode, ran.stdout

    def test_each_run_step_runs_in_its_own_child(self):
        rc, out = self.run_in()
        self.assertEqual(rc, 0, out)
        for step in ("hello.run", "rg.search", "rg.count"):
            self.assertIn(f"PASS {step}\n", out)
        self.assertIn("SUMMARY total 10 pass 10 fail 0", out)

    def test_a_child_already_there_fails_its_step(self):
        rc, out = self.run_in(taken=1)
        self.assertEqual(rc, 1, out)
        self.assertRegex(out, r"FAIL hello.run: \S*/run/child/3: File exists \(os error 17\)\n")
        self.assertIn("PASS rg.search\n", out)

    def test_a_named_file_the_tool_does_not_hold_fails_its_step(self):
        rc, out = self.run_in(bare=1)
        self.assertEqual(rc, 1, out)
        self.assertIn("PASS hello.run\n", out)
        self.assertRegex(out, r"FAIL rg.search: \S*/run/child/7: No such file or directory \(os error 2\)\n")


if __name__ == "__main__":
    unittest.main()
