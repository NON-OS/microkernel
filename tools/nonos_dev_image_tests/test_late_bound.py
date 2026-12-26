# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""nonos/user_timeouts holds a timed wait to LATE_MS past its deadline on
hardware (userland/nonos_musl/test/nonos/late_bound.h); a row on an emulated
machine names the bound it measured in USER_TIMEOUTS_LATE_MS, with why in
its steps file, and anything else keeps LATE_MS. Compiled here by the C
compiler of the build machine."""

import os
import re
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
NONOS = ROOT / "userland/nonos_musl/test/nonos"
STEPS = ROOT / "userland/nonos_musl/test/user-rendezvous.steps"

PROGRAM = r"""
#include <stdio.h>
#include "late_bound.h"
int main(void) { printf("%ld\n", late_bound_ms()); return 0; }
"""


def cc():
    return shutil.which("cc") or shutil.which("gcc") or shutil.which("clang")


@unittest.skipUnless(cc(), "no C compiler on this machine")
class LateBound(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.dir = tempfile.TemporaryDirectory()
        src = Path(cls.dir.name) / "t.c"
        src.write_text(PROGRAM)
        cls.exe = Path(cls.dir.name) / "t"
        subprocess.run([cc(), "-std=c11", "-Wall", "-Werror", "-I", str(NONOS), str(src), "-o", str(cls.exe)],
                       check=True)

    @classmethod
    def tearDownClass(cls):
        cls.dir.cleanup()

    def bound(self, value=None):
        env = {k: v for k, v in os.environ.items() if k != "USER_TIMEOUTS_LATE_MS"}
        if value is not None:
            env["USER_TIMEOUTS_LATE_MS"] = value
        return int(subprocess.run([str(self.exe)], env=env, capture_output=True, text=True, check=True).stdout)

    def test_hardware_keeps_twenty_ms(self):
        self.assertEqual(self.bound(), 20)

    def test_a_row_names_its_measured_bound(self):
        self.assertEqual(self.bound("30"), 30)

    def test_a_bound_out_of_shape_is_not_taken(self):
        for bad in ("", "0", "-5", "1001", "30ms", "3e1"):
            with self.subTest(bad):
                self.assertEqual(self.bound(bad), 20)


class Row(unittest.TestCase):
    def test_the_row_names_its_bound_and_why(self):
        text = STEPS.read_text()
        typed = re.search(r"^type:USER_TIMEOUTS_LATE_MS=(\d+) libc-test 3$", text, re.M)
        self.assertIsNotNone(typed)
        said = re.search(r"woke a timed wait (\d+) ms late", text.replace("\n# ", " "))
        self.assertIsNotNone(said, "the steps file says what it measured")
        self.assertGreater(int(typed.group(1)), int(said.group(1)))

    def test_the_case_uses_the_bound_and_says_it(self):
        text = (NONOS / "user_timeouts.c").read_text()
        self.assertIn('#include "late_bound.h"', text)
        self.assertIn("took <= want + bound_ms * 1000", text)
        self.assertIn("of a bound of %ld ms", text)


if __name__ == "__main__":
    unittest.main()
