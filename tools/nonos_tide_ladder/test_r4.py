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
"""The boot of R4: 16 GB, the 70B laid beside one pinned model, ended at the last line of the R4
pass; its report built from the lines of the gate."""

import os
import re
import tempfile
import types
import unittest

from . import r4
from .table import files

LINES = ("[TIDE] tier 16g: heap 4096 MiB\n"
         "[TIDE-GATE] class 16g coder-32b: failed at open: errno -2\n"
         "[TIDE-GATE] class 16g-r4 r1-llama-70b: 32 sessions, 9 waves, 256 tokens, "
         "28.44 tokens per wave, 180000 ms, 1.42 tokens/s together\n"
         "[TIDE-GATE] class 16g-r4 r1-llama-70b: determinism rate 32 of 32 records re-ran\n"
         "[TIDE-SPEED] class 16g-r4 r1-llama-70b: prompt 512 tokens, first token 90000 ms, "
         "5.69 tokens/s prompt; 128 tokens in 1280000 ms, 0.10 tokens/s decode\n"
         "[TIDE-R4] r1-llama-70b: read 5539840 MiB in 1370000 ms over 129 waves, 4240 MB/s\n"
         "[TIDE-R4] done\n")


class R4(unittest.TestCase):
    def test_the_boot_lays_the_planner_at_16_gb_and_ends_at_the_r4_pass(self):
        with tempfile.TemporaryDirectory() as d:
            args = r4.argv({"coder-1.5b"}, files(), d, "img", "s.log", 8, 100)
        self.assertEqual(args[args.index("--mem") + 1], "16384M")
        self.assertEqual(args[args.index("--model") + 1], "coder-1.5b")
        planner = os.path.join(d, files()["r1-llama-70b"][0][0])
        self.assertEqual(args[args.index("--with") + 1], planner)
        self.assertTrue(re.search(args[args.index("--expect") + 1], "x [TIDE-R4] done\n"))
        self.assertEqual(args[args.index("--data-cache") + 1], "none", "read past the page cache")

    def test_the_report_holds_the_agents_and_the_single_session(self):
        with tempfile.TemporaryDirectory() as d:
            def boot(name, args, serial):
                with open(serial, "w") as f:
                    f.write(LINES)
                return 0, LINES
            a = types.SimpleNamespace(out=d, models=d, image="img", smp=8, timeout=100)
            report = r4.run(a, {"coder-1.5b"}, files(), boot)
            self.assertEqual(open(os.path.join(d, "r4.md")).read(), report)
        self.assertIn("| 16g-r4 | 16384M | 16g (4096) | r1-llama-70b | 32 | 9 | 28.44 | 1.42 "
                      "| 32 of 32 | 0 |", report)
        self.assertIn("| 16g-r4 | 16384M | r1-llama-70b | 512 | 90000 | 5.69 | 128 | 0.10 |", report)
        self.assertIn("data disk cache=none (O_DIRECT)", report)
        self.assertIn("[TIDE-R4] done", report)
        self.assertIn("read 5539840 MiB in 1370000 ms over 129 waves, 4240 MB/s", report)


if __name__ == "__main__":
    unittest.main()
