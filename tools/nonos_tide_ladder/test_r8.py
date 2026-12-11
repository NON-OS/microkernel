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
"""R8 boots the 30B MoE at 8 GB with its fit and an uncached data disk, and
r8.md sets its decode rate beside llama.cpp at 32 GB, or says what is
missing; the guest runs R8 at 32 GB on the same model."""

import re
import unittest

from . import r8
from .table import files

SERIAL = ("[TIDE-FIT] qwen3-30b-a3b fitted to 4096 MiB: full 3.10 tokens/s, 3201 MiB read a "
          "wave; fitted 4.40 tokens/s, 1763 MiB read a wave; the same tokens\n")
BENCH = [("8g-r8", "qwen3-30b-a3b", ("00af635", "Xeon", 120.0, 2.20, 900), "cap", None)]


class R8(unittest.TestCase):
    def test_the_boot_is_8g_with_the_fit_and_no_host_cache(self):
        args = r8.argv("/f/tide-fitted-ab", {"qwen3-30b-a3b"}, files(), "/m", "/img", "/s.log",
                       8, 600)
        self.assertEqual(args[args.index("--model") + 1], "qwen3-30b-a3b")
        self.assertEqual(args[args.index("--mem") + 1], "8192M")
        self.assertEqual(args[args.index("--expect") + 1], re.escape("[TIDE-FIT] done"))
        self.assertEqual(args[-2:], ["--data-cache", "none"])
        self.assertIn("/f/tide-fitted-ab", args)

    def test_r8_md_sets_both_sides_and_the_ratio(self):
        out = r8.versus(SERIAL, BENCH)
        self.assertIn("| NONOS, streamed whole | 8192M | 3.10 |", out)
        self.assertIn("| NONOS, fitted to 4096 MiB | 8192M | 4.40 |", out)
        self.assertIn("| llama.cpp 00af635 | 32768M | 2.20 |", out)
        self.assertIn("NONOS best at 8 GB against llama.cpp at 32 GB: 2.00x", out)
        self.assertIn("fitted tokens the same", out)

    def test_a_missing_side_is_said_not_counted(self):
        self.assertEqual(r8.versus("", BENCH), "R8: no [TIDE-FIT] line\n")
        failed = [("8g-r8", "qwen3-30b-a3b", "bench failed, see x", "cap", None)]
        self.assertEqual(r8.versus(SERIAL, failed), "R8: llama.cpp: bench failed, see x\n")
        self.assertEqual(r8.versus(SERIAL, []), "R8: llama.cpp: none\n")

    def test_the_guest_runs_the_same_model_at_32g(self):
        self.assertEqual(r8.LLAMA[3], r8.CLASS[3])
        self.assertEqual(r8.LLAMA_MEMORY, "32768M")


if __name__ == "__main__":
    unittest.main()
