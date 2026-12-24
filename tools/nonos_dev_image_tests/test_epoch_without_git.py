# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A tree with no .git, a source tarball or a git archive, builds the same
kernel twice: make gives it the time nix pins, never the clock, and the
kernel takes its build time from SOURCE_DATE_EPOCH alone."""

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PINNED = (ROOT / "tools" / "nix" / "source-date-epoch").read_text().strip()
PRINT = "print-epoch: ; @echo $(SOURCE_DATE_EPOCH)"


def epoch_in(tree):
    env = {k: v for k, v in os.environ.items() if k != "SOURCE_DATE_EPOCH"}
    env["GIT_CEILING_DIRECTORIES"] = str(tree.parent)
    result = subprocess.run(
        ["make", "-s", "--no-print-directory", "-f", "mk/00-config.mk", f"--eval={PRINT}", "print-epoch"],
        cwd=tree, env=env, text=True, capture_output=True, check=True,
    )
    # The config prints its banner as it is read; the time is the last word.
    return result.stdout.split()[-1]


class EpochWithoutGitTests(unittest.TestCase):
    def test_make_gives_the_pinned_time_on_every_build(self):
        with tempfile.TemporaryDirectory() as tmp:
            tree = Path(tmp) / "src"
            (tree / "mk" / "top").mkdir(parents=True)
            (tree / "tools" / "nix").mkdir(parents=True)
            shutil.copy(ROOT / "mk" / "00-config.mk", tree / "mk" / "00-config.mk")
            shutil.copy(ROOT / "mk" / "top" / "choice.mk", tree / "mk" / "top" / "choice.mk")
            shutil.copy(ROOT / "tools" / "nix" / "source-date-epoch", tree / "tools" / "nix" / "source-date-epoch")
            first, second = epoch_in(tree), epoch_in(tree)
        self.assertEqual(first, PINNED)
        self.assertEqual(second, PINNED)

    def test_the_kernel_reads_no_clock_as_it_builds(self):
        build = (ROOT / "build.rs").read_text()
        for clock in ("SystemTime", "Instant::now", "Utc::now", "Local::now"):
            with self.subTest(clock=clock):
                self.assertNotIn(clock, build)
        self.assertIn('env::var("SOURCE_DATE_EPOCH")', build)


if __name__ == "__main__":
    unittest.main()
