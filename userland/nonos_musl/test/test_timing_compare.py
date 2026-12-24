# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""timing-compare.py: the lines it reads and what it says of two boots."""
import importlib.util
import pathlib
import unittest

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("timing_compare", HERE / "timing-compare.py")
tc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tc)

BEFORE = """noise
nonos/user_timing: ipc call and reply median 2000 ns p99 4000 ns over 10000\r
nonos/user_timing: futex wake, no waiter median 300 ns p99 0 ns over 10000
"""
AFTER = """nonos/user_timing: ipc call and reply median 2100 ns p99 3000 ns over 10000
nonos/user_timing: futex wake, no waiter median 300 ns p99 500 ns over 10000
nonos/user_timing: map and unmap one page median 9000 ns p99 12000 ns over 10000
"""


class Compare(unittest.TestCase):
    def test_it_reads_each_call_and_its_two_figures(self):
        self.assertEqual(tc.read(BEFORE), {"ipc call and reply": (2000, 4000), "futex wake, no waiter": (300, 0)})

    def test_it_says_how_far_each_figure_moved(self):
        rows, lone = tc.table(tc.read(BEFORE), tc.read(AFTER))
        self.assertEqual(rows[1], ("ipc call and reply", 2000, 2100, 5.0, 4000, 3000, -25.0))
        self.assertIsNone(rows[0][6], "a move from zero is not a percent")
        self.assertEqual(lone, ["map and unmap one page"])

    def test_a_boot_that_timed_less_is_a_failure(self):
        import tempfile, os
        with tempfile.TemporaryDirectory() as d:
            b, a = os.path.join(d, "b"), os.path.join(d, "a")
            open(b, "w").write(BEFORE)
            open(a, "w").write(AFTER)
            self.assertEqual(tc.main(["x", b, a]), 1)
            open(a, "w").write(BEFORE)
            self.assertEqual(tc.main(["x", b, a]), 0)
            open(a, "w").write("nothing")
            self.assertEqual(tc.main(["x", b, a]), 1)


if __name__ == "__main__":
    unittest.main()
