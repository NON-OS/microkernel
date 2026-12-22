# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""The FAIL lines of a run: every one a boot or a case printed is listed
with the log it came from, a line that only contains the letters inside a
longer word is not, and a run with any of them ends non-zero.

    python3 -m unittest benchmarks/kernel-latency/test_failures.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import failures  # noqa: E402

BOOT = ("NONOS latency ipc call and reply: p50=16568 p90=20728 n=2000 clock=tsc\r\n"
        "spawn proof FAIL copy form\r\n"
        "spawn proof FAIL stack guard page\r\n"
        "[BENCH] 539 init_enter_userspace\r\n")


class Failures(unittest.TestCase):
    def test_spawn_proof_failures_are_caught(self):
        self.assertEqual(failures.lines(BOOT), ["spawn proof FAIL copy form", "spawn proof FAIL stack guard page"])

    def test_every_form_is_caught_and_no_longer_word(self):
        text = "a: FAILED\nb FAILURE\nc FAILS\nFAILOVER started\nnot failed here\nLINUX latency x: FAIL y\n"
        self.assertEqual(failures.lines(text), ["a: FAILED", "b FAILURE", "c FAILS", "LINUX latency x: FAIL y"])

    def test_section_names_each_log_and_counts(self):
        case = "LINUX latency futex call and reply: p50=900 p90=1200 n=2000 clock=tsc\n"
        text, n = failures.section([("NONOS, KVM guest", "/out/nonos-0.log", case + BOOT, None),
                                    ("Linux, host", "/out/host-0.log", case + "LINUX LATENCY DONE\n", None)])
        self.assertEqual(n, 2)
        self.assertIn("- NONOS, KVM guest, nonos-0.log: `spawn proof FAIL copy form`", text)
        clean = failures.section([("Linux, host", "/h", case, None)])
        self.assertEqual(clean, ("No run failed, and no line of any run says FAIL.\n", 0))

    def test_the_kernel_log_is_not_judged(self):
        self.assertEqual(failures.lines("LINUX dmesg [ 0.2] ata1: FAILED\nLINUX x: FAIL y\n"), ["LINUX x: FAIL y"])

    def test_a_run_that_did_not_run_is_a_failure(self):
        # The NONOS image did not build: latency.sh failed and left no log.
        text, n = failures.section([("NONOS, KVM guest", "/out/nonos-0.log", "", "latency.sh exited 2")])
        self.assertEqual(n, 2)
        self.assertIn("- NONOS, KVM guest, nonos-0.log: the run failed: latency.sh exited 2", text)
        self.assertIn("- NONOS, KVM guest, nonos-0.log: the log holds no latency line", text)
        self.assertNotIn("No run failed", text)


if __name__ == "__main__":
    unittest.main()
