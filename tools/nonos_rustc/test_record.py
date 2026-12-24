# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What a failed rg.build records (userland/nonos_rustc/cargo.md): what
rustc wrote to its stderr goes back to cargo line by line, cargo prints
its diagnostics to out/cargo.log, and the record holds the last lines of
that log, each cut, so the error of rustc reaches the serial console and
the one line of the record stays bounded (drive/run.rs, drive/steps.rs)."""

import re
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DRIVE = ROOT / "userland/nonos_rustc/drive"


class Record(unittest.TestCase):
    def test_the_last_lines_are_kept_and_cut(self):
        with tempfile.TemporaryDirectory() as out:
            exe = Path(out) / "run-test"
            subprocess.run(["rustc", "--edition", "2024", "--test", str(DRIVE / "run.rs"), "-o", str(exe)],
                           cwd=ROOT, check=True, capture_output=True)
            ran = subprocess.run([str(exe)], capture_output=True, text=True)
        self.assertEqual(ran.returncode, 0, ran.stdout + ran.stderr)
        self.assertIn("test result: ok. 4 passed; 0 failed", ran.stdout)

    def test_a_failed_build_records_the_bounded_tail_of_the_log(self):
        steps = (DRIVE / "steps.rs").read_text()
        self.assertIn("run::last(&log, LOG_LINES, LOG_WIDTH)", steps)
        self.assertNotIn("run::tail(&log)", steps)
        lines = int(re.search(r"const LOG_LINES: usize = (\d+);", steps).group(1))
        width = int(re.search(r"const LOG_WIDTH: usize = (\d+);", steps).group(1))
        # A rendered link error with a few undefined symbols fits; the
        # record stays a line the console takes.
        self.assertGreaterEqual(lines, 24)
        self.assertLessEqual(lines * (width + 3), 8192)

    def test_the_stderr_of_rustc_reaches_cargo_before_its_exit_code(self):
        exe = (DRIVE / "cargo_exec.rs").read_text()
        body = exe[exe.index("impl Executor for InProcess"):]
        order = ["let (code, written) = run(&rustc, cmd)?;", "replay(&written.stderr, on_stderr_line)?;",
                 'format!("rustc exited {code}")']
        at = [body.index(o) for o in order]
        self.assertEqual(at, sorted(at))
        self.assertIn("Shell::from_write(Box::new(log))", (DRIVE / "cargo_lib.rs").read_text())


if __name__ == "__main__":
    unittest.main()
