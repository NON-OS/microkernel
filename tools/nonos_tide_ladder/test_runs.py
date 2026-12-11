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
"""The ladder tables of the gate timed runs beside those of a member: the
16 GB class draft and its [TIDE-DRAFT] lines, and the coders' copy runs
([TIDE-COPY])."""

import unittest

from . import copies, memo, train
from .draft import draft_table, drafts
from .table import classes, files


class Runs(unittest.TestCase):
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
    def test_copy_runs_become_their_table(self):
        serial = ("[TIDE-COPY] class 8g coder-7b: 256 tokens of a 1312 token file; without 25600 ms, "
                  "10.00 tokens/s; with 6400 ms, 39.84 tokens/s; speedup 4.00; copied 230 of 256 "
                  "tokens (89%), 8.53 tokens a wave; the same tokens\n"
                  "[TIDE-COPY] class 8g r1-qwen-7b: failed at vocabulary: errno -22\n")
        self.assertEqual(copies.copies(serial), [("8g", "coder-7b", 1312, "10.00", "39.84", "4.00",
                                                   89, "8.53", True)])
        out = copies.copy_table([("8g", "8192M", 0, serial)])
        self.assertIn("| 8g | coder-7b | 1312 | 39.84 / 10.00 | 4.00 | 89% | 8.53 | the same |", out)
        self.assertIn("| 8g | r1-qwen-7b | - | failed at vocabulary, errno -22 |", out)
        self.assertEqual(copies.copy_table([("4g", "4096M", 0, "")]), "")


    def test_memo_runs_become_their_table(self):
        serial = ("[TIDE-MEMO] class 8g coder-7b: 129 tokens in 9000 ms over 129 waves; again in 2 ms "
                  "over 0 waves, answered from the memo; the same tokens\n")
        self.assertEqual(memo.memos(serial), [("8g", "coder-7b", 129, 9000, 129, 2, 0, True, True)])
        self.assertIn("| 8g | coder-7b | 129 | 9000, 129 | 2, 0 | from the memo | the same |",
                      memo.memo_table([("8g", "8192M", 0, serial)]))
        self.assertEqual(memo.memo_table([("4g", "4096M", 0, "")]), "")


    def test_night_runs_become_their_table(self):
        serial = ("[TIDE-TRAIN] class 16g coder-32b: 14 lessons, 504 examples learned, held-out 61 -> 97 "
                  "of 168; kept adapter 1a2b3c4d; 41000 ms, 22 MiB\n")
        self.assertEqual(train.trains(serial), [("16g", "coder-32b", 14, 504, 61, 97, 168,
                                                 "kept adapter 1a2b3c4d", 41000, 22)])
        self.assertIn("| 16g | coder-32b | 14 | 504 | 61 / 97 of 168 | kept adapter 1a2b3c4d | 41000 | 22 |",
                      train.train_table([("16g", "16384M", 0, serial)]))
        self.assertEqual(train.train_table([("4g", "4096M", 0, "")]), "")


if __name__ == "__main__":
    unittest.main()
