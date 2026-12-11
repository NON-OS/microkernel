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
"""The ladder reads the classes the ABI names, lays each class set the
way the launcher can, ends each boot at the timed run of its last member, refuses
to start with the file of a member missing, and tabulates the lines of the gate."""

import os
import tempfile
import unittest

from .plan import argv, expect, missing
from . import fit
from .draft import draft_table, drafts
from .speed import failures, speed_table, speeds
from .summary import records, rows, table, twice
from .table import MEMORY, classes, files


class Ladder(unittest.TestCase):
    def test_the_classes_are_the_abi_s(self):
        names = [c[0] for c in classes()]
        self.assertEqual(names, ["4g", "8g", "16g", "32g", "64g"])
        self.assertEqual(set(names), set(MEMORY))
        self.assertEqual(classes()[0][3], [("coder-1.5b", "all", "streamed")])
        set_files = files()
        for _, _, _, members in classes():
            for tier, _, _ in members:
                self.assertIn(tier, set_files, tier)
        self.assertEqual(len(set_files["coder-32b"]), 3, "a split model's parts")

    def test_a_class_boots_with_its_set_at_its_memory(self):
        c8 = classes()[1]
        pinned = {"coder-7b"}
        set_files = files()
        args = argv(c8, pinned, set_files, "/m", "/img", "/s.log", 8, 600)
        self.assertEqual(args[args.index("--model") + 1], "coder-7b")
        self.assertEqual(args[args.index("--with") + 1], "/m/DeepSeek-R1-Distill-Qwen-7B-Q4_K_M.gguf")
        self.assertEqual(args[args.index("--mem") + 1], "8192M")
        self.assertEqual(args[-1], "[TIDE-GATE] class 8g: timed runs done")
        self.assertIn("--fresh", args)
        with self.assertRaises(ValueError):
            argv(c8, set(), set_files, "/m", "/img", "/s.log", 8, 600)

    def test_a_missing_file_is_named_before_anything_boots(self):
        c8 = classes()[1]
        set_files = files()
        with tempfile.TemporaryDirectory() as d:
            need = os.path.join(d, "DeepSeek-R1-Distill-Qwen-7B-Q4_K_M.gguf")
            self.assertEqual(missing(c8[3], {"coder-7b"}, set_files, d), [need])
            with open(need, "wb") as f:
                f.truncate(12)
            self.assertEqual(missing(c8[3], {"coder-7b"}, set_files, d), [need], "wrong length")
            self.assertEqual(missing(c8[3], {"coder-7b", "r1-qwen-7b"}, set_files, d), [])

    def test_the_gate_lines_become_the_table(self):
        serial = ("[TIDE] tier 8g: heap 5619 MiB\n"
                  "[TIDE-GATE] class 8g coder-7b: 4 sessions, 8 waves, 32 tokens, 4.00 tokens per wave\n"
                  "[TIDE-GATE] class 8g coder-7b: determinism rate 4 of 4 records re-ran byte for byte\n")
        self.assertEqual(rows(serial), [("8g", "coder-7b", 4, 8, 32, "4.00", 4, 4)])
        out = table([("8g", "8192M", 0, serial), ("4g", "4096M", 1, "")])
        self.assertIn("| 8g | 8192M | 8g (5619) | coder-7b | 4 | 8 | 4.00 | 4 of 4 | 0 |", out)
        self.assertIn("| 4g | 4096M | none | - | 0 | 0 | - | 0 of 0 | 1 |", out)
        self.assertEqual(expect("4g", [("coder-1.5b", "all", "streamed")]),
                         "[TIDE-GATE] class 4g: timed runs done")

    def test_the_timed_runs_become_their_table(self):
        serial = ("[TIDE-SPEED] class 8g coder-7b: prompt 512 tokens, first token 2048 ms, "
                  "250.00 tokens/s prompt; 128 tokens in 6400 ms, 20.00 tokens/s decode\n"
                  "[TIDE-SPEED] class 8g r1-qwen-7b: failed at wave: errno -5\n")
        self.assertEqual(speeds(serial), [("8g", "coder-7b", 512, 2048, "250.00", 128, 6400, "20.00")])
        self.assertEqual(failures(serial), [("8g", "r1-qwen-7b", "wave", -5)])
        out = speed_table([("8g", "8192M", 0, serial)])
        self.assertIn("| 8g | 8192M | coder-7b | 512 | 2048 | 250.00 | 128 | 20.00 |", out)
        self.assertIn("| 8g | 8192M | r1-qwen-7b | failed at wave, errno -5 |", out)

    def test_the_16g_class_drafts_and_its_runs_become_their_table(self):
        c16 = classes()[2]
        self.assertIn(("coder-0.5b", "draft", "held"), c16[3])
        self.assertIn("coder-0.5b", files())
        serial = ("[TIDE-DRAFT] class 16g coder-32b with coder-0.5b: k 4, 128 tokens in 16000 ms, "
                  "8.00 tokens/s; without 32000 ms, 4.00 tokens/s; speedup 2.00; "
                  "drafted 77 of 129 tokens (59%), 2.58 tokens a wave\n"
                  "[TIDE-DRAFT] class 16g r1-llama-70b with coder-0.5b: failed at session: errno 22\n")
        self.assertEqual(drafts(serial), [("16g", "coder-32b", "coder-0.5b", 4, "8.00", "4.00",
                                           "2.00", 59, "2.58")])
        out = draft_table([("16g", "16384M", 0, serial)])
        self.assertIn("| 16g | coder-32b | coder-0.5b | 4 | 8.00 / 4.00 | 2.00 | 59% | 2.58 |", out)
        self.assertIn("| 16g | r1-llama-70b | coder-0.5b | - | failed at session, errno 22 |", out)
        self.assertEqual(draft_table([("8g", "8192M", 0, "")]), "")
    def test_b7_boots_at_32g_with_the_model_and_its_fit(self):
        args = fit.argv("/f/tide-fitted-ab", {"qwen3-30b-a3b"}, files(), "/m", "/img", "/s.log", 8, 600)
        self.assertEqual(args[args.index("--model") + 1], "qwen3-30b-a3b")
        self.assertEqual(args[args.index("--mem") + 1], "32768M")
        self.assertEqual(args[-2:], ["--with", "/f/tide-fitted-ab"])
        self.assertEqual(args[args.index("--expect") + 1], "[TIDE-FIT] done")
        with self.assertRaises(ValueError):
            fit.argv("/f/model.gguf", {"qwen3-30b-a3b"}, files(), "/m", "/img", "/s.log", 8, 600)
        serial = ("[TIDE-FIT] qwen3-30b-a3b fitted to 4096 MiB: full 9.50 tokens/s, 3201 MiB read a "
                  "wave; fitted 14.25 tokens/s, 1763 MiB read a wave; the same tokens\n")
        self.assertEqual(fit.fits(serial), [("qwen3-30b-a3b", 4096, "9.50", 3201, "14.25", 1763, True)])
        self.assertIn("| qwen3-30b-a3b | 4096 MiB | 9.50 / 14.25 | 3201 / 1763 | the same |",
                      fit.fit_table(serial))
        self.assertEqual(fit.fit_table("[TIDE-FIT] no fit is pinned\n"),
                         "B7: [TIDE-FIT] no fit is pinned\n")

    def test_two_machines_agree_record_for_record(self):
        a, b = "1" * 64, "2" * 64
        log = lambda *ds: "".join(f"[TIDE] nevl 0403 0004 {d}0000000001\n" for d in ds)
        self.assertEqual(records(log(a, b)), [a, b])
        self.assertEqual(twice(log(a, b), log(a, b)), (2, 2))
        self.assertEqual(twice(log(a, b), log(a, a)), (1, 2))
        self.assertEqual(twice(log(a, b), log(a)), (1, 2), "a record missing is not identical")
        self.assertEqual(twice("", ""), (0, 0))


if __name__ == "__main__":
    unittest.main()
