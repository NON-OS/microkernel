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
"""The recorder gate reads the lines src/city/recorder_lines.rs writes."""

import os
import re
import unittest

from .recorder import fork, last, replay, said

SOURCE = os.path.join(os.path.dirname(__file__), "../../userland/capsule_city/src/city/recorder_lines.rs")
F, P = "ab" * 16, "cd" * 16
LOG = (
    "[NONOS] boot\n"
    "[CITY-REC] live playhead at 50000 ms of 1000..80000\n"
    f"[CITY-REC] fork {F} cut from {P} at record 41, parent kept\n"
    f"[CITY-REC] recordings {P}.nevl {F}.nevl\n"
    f"[CITY-REC] replay {F}.nevl: 2 logs, 44 records, the live log's first 3: same city yes\n"
)


class Lines(unittest.TestCase):
    def test_the_capsule_writes_what_is_read(self):
        with open(SOURCE) as f:
            src = f.read()
        for words in ("[CITY-REC] {what}", "playhead at {at} ms of", "cut from {from} at record",
                      "parent {kept}", "recordings {}", "logs, {records} records",
                      "the live log's first {saved}: same city {same}"):
            self.assertIn(words, src)

    def test_the_lines_read(self):
        self.assertEqual(len(said(LOG)), 4)
        self.assertEqual(last(LOG, "recordings").split()[1:], [f"{P}.nevl", f"{F}.nevl"])
        self.assertEqual(fork(last(LOG, "fork ")), {"fork": F, "parent": P, "at_record": 41})
        r = replay(last(LOG, f"replay {F}.nevl:"))
        self.assertEqual((r["logs"], r["records"], r["saved_records"], r["same_city"]), (2, 44, 3, True))

    def test_refusals(self):
        with self.assertRaisesRegex(ValueError, "not kept"):
            fork(f"fork {F} cut from {P} at record 41, parent no room")
        with self.assertRaisesRegex(ValueError, "not a replay of the live log"):
            replay(f"replay {F}.nevl: 2 logs, 44 records, not the live log")
        self.assertFalse(replay(re.sub("yes$", "no", last(LOG, "replay ")))["same_city"])
        self.assertIsNone(last(LOG, "nothing"))


if __name__ == "__main__":
    unittest.main()
