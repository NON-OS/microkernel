# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Where cc-test starts a program it built (userland/nonos_llvm/cc/child.c
and steps_run.c, ADR 0006, side child page): run step k in <run>/child/<k>,
made for it with an empty out/ and a copy of each file the step names, the
image read from under <run>/tool by its absolute path. The program sees
nothing of the tool; both starts of a step share its child; a child
directory already there fails the step; a file the step names that the
tool does not hold fails it too. The runner is child_build.py."""

import os
import subprocess
import tempfile
import unittest
from pathlib import Path

from nonos_llvm.child_build import DRIVE, FILES, build


class Children(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.tmp.cleanup)
        out = Path(cls.tmp.name)
        (out / "drive.c").write_text(DRIVE)
        cls.exe = build(out, "cc-test", FILES)
        cls.no_sql = build(out, "cc-test-no-sql", {k: v for k, v in FILES.items() if k != "work/test.sql"})

    def run_in(self, exe, **fake):
        with tempfile.TemporaryDirectory() as parent:
            env = {"PATH": os.environ.get("PATH", ""), "CC_TEST_WORK": str(Path(parent) / "run"), "LC_ALL": "C"}
            env.update({f"FAKE_{k.upper()}": "1" for k in fake})
            ran = subprocess.run([str(exe)], cwd=parent, env=env, capture_output=True, text=True)
            self.assertEqual(os.listdir(parent), [], "the run was not removed")
        return ran.returncode, ran.stdout

    def test_each_run_step_runs_in_its_own_child(self):
        rc, out = self.run_in(self.exe)
        self.assertEqual(rc, 0, out)
        for step in ("hello.run", "sqlite3.memory", "sqlite3.file"):
            self.assertIn(f"PASS {step}\n", out)
        self.assertIn("SUMMARY total 10 pass 10 fail 0", out)

    def test_a_child_already_there_fails_its_step(self):
        rc, out = self.run_in(self.exe, taken=1)
        self.assertEqual(rc, 1, out)
        self.assertRegex(out, r"FAIL hello.run: \S*/run/child/7: File exists\n")
        self.assertIn("PASS sqlite3.memory\n", out)

    def test_a_named_file_the_tool_does_not_hold_fails_its_step(self):
        rc, out = self.run_in(self.no_sql)
        self.assertEqual(rc, 1, out)
        self.assertIn("PASS hello.run\n", out)
        self.assertRegex(out, r"FAIL sqlite3.memory: \S*/run/child/8: No such file or directory\n")


if __name__ == "__main__":
    unittest.main()
