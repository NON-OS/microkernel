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
"""The full-walk verdict without a guest: a crash line anywhere in a boot,
between rows or after the last, fails the walk though every row passed; a
row not judged, or one skipped, fails it; a walk with no rows fails; a test
that only names the word panic is no crash; and the areas name every area
the release asks for, no row twice, and show what no row proves yet.

    python3 -m unittest tools/nonos_full_walk/test_full_walk.py"""

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import nonos_full_walk as fw  # noqa: E402


def walk(d, rows, boots):
    (d / "results.jsonl").write_text("".join(json.dumps(r) + "\n" for r in rows))
    for n, text in enumerate(boots, 1):
        (d / f"boot-{n}").mkdir()
        (d / f"boot-{n}" / "serial.log").write_text(text)


PASS = {"row": "a", "status": "pass", "judged": True}


class Verdict(unittest.TestCase):
    def verdict(self, rows, boots):
        with tempfile.TemporaryDirectory() as d:
            walk(Path(d), rows, boots)
            return fw.verdict(d)

    def test_every_row_passed_and_no_crash_passes(self):
        ok, text = self.verdict([PASS], ["[INIT] up\nPASS nonos/panic_handler\n"])
        self.assertTrue(ok)
        self.assertTrue(text.startswith("FULL WALK: PASS (1 of 1 rows passed, 0 crash lines)"))

    def test_a_crash_between_rows_fails_a_walk_whose_rows_passed(self):
        for line in ("[PANIC PF] kernel stack overflow", "[FATAL] context lost",
                     "thread 'main' panicked at src/main.rs:3:5", "[TRAP] fault while reporting a fault"):
            ok, text = self.verdict([PASS], ["[INIT] up\n", f"x\n{line}\n"])
            self.assertFalse(ok, line)
            self.assertIn(f"- crash in boot-2: {line}", text)

    def test_a_crash_in_the_boot_of_a_group_folder_fails(self):
        with tempfile.TemporaryDirectory() as d:
            walk(Path(d), [PASS], ["[INIT] up\n"])
            (Path(d) / "m3-smp-1" / "boot-1").mkdir(parents=True)
            (Path(d) / "m3-smp-1" / "boot-1" / "serial.log").write_text("[FATAL] context lost\n")
            ok, text = fw.verdict(d)
        self.assertFalse(ok)
        self.assertIn("- crash in m3-smp-1/boot-1: [FATAL] context lost", text)

    def test_a_row_skipped_or_not_judged_fails(self):
        self.assertFalse(self.verdict([PASS, {"row": "b", "status": "skipped", "reason": "gone"}], [""])[0])
        self.assertFalse(self.verdict([{"row": "a", "status": "pass"}], [""])[0])
        self.assertFalse(self.verdict([], [""])[0])


class Areas(unittest.TestCase):
    def test_the_areas_of_the_release_are_named_and_no_row_twice(self):
        names = [n for n, _ in fw.areas()]
        for want in ("City", "Network", "Update and recovery", "Power Off"):
            self.assertTrue(any(want in n for n in names), want)
        rows = [r for _, rs in fw.areas() for r in rs]
        self.assertEqual(len(rows), len(set(rows)))

    def test_what_no_row_proves_is_shown(self):
        text = fw.coverage(["x", "y"], [("A", ["x", "z"]), ("B", [])])
        self.assertEqual(text, "A: x\n  named, no row yet: z\nB: no row yet\nother: y\n")
        owed = fw.coverage(["x"], [("A", ["x"]), ("B", [])], {"A": "B01", "B": "B10"})
        self.assertEqual(owed, "A: x\nB: no row yet (awaits B10)\n")

    def test_every_area_names_who_owes_its_rows(self):
        self.assertTrue(all(fw.owners().values()))


if __name__ == "__main__":
    unittest.main()
