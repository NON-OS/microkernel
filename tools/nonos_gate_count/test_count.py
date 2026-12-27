# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The count of the release rows: taken from the gate pages of this tree and
held to README and the notes; every place they could part, planted in a copy
of the pages, found; and the figures written back from the count."""

import os
import subprocess
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "tools"))

import nonos_gate_count as g  # noqa: E402


def tree():
    files = {}

    def read(path):
        if path not in files:
            with open(os.path.join(ROOT, path), encoding="utf-8") as f:
                files[path] = f.read()
        return files[path]
    return files, read


class Count(unittest.TestCase):
    def test_this_tree_counts_and_its_pages_agree(self):
        _, read = tree()
        total, ids = g.count(read)
        self.assertEqual(g.check(read, total, ids), [])
        self.assertEqual(total, sum(int(n) for _, n in g.PART.findall(read(g.PARTS))))
        self.assertIn("S1", ids)

    def test_a_page_whose_rows_part_from_its_list_is_refused(self):
        files, read = tree()
        page = "docs/release/0.9.4/design.md"
        text = read(page)
        last = [l for l in text.splitlines() if l.startswith("| ") and not l.startswith("| Row")][-1]
        files[page] = text.replace(last + "\n", "", 1)
        with self.assertRaisesRegex(g.CountError, "design.md has"):
            g.count(read)

    def test_the_gates_page_held_to_the_parts_and_to_its_rows(self):
        cases = [
            (lambda t: t.replace("README.md), 323 rows.", "README.md), 322 rows."), "the rows of the parts"),
            (lambda t: t.replace("Passed today: 3 rows (S1, S3, A1).", "Passed today: 4 rows (S1, S3, A1)."), "says 4 and names 3"),
            (lambda t: t.replace("Passed today: 3 rows (S1, S3, A1).", "Passed today: 3 rows (S1, S2, A1)."), "S2 is named passed"),
            (lambda t: t.replace("Passed today: 3 rows", "Passed so far: 3 rows"), "no line Passed today"),
        ]
        for plant, why in cases:
            with self.subTest(why=why):
                files, read = tree()
                files[g.GATES] = plant(read(g.GATES))
                self.assertNotEqual(files[g.GATES], open(os.path.join(ROOT, g.GATES), encoding="utf-8").read())
                with self.assertRaisesRegex(g.CountError, why):
                    g.count(read)

    def test_each_figure_of_readme_and_the_notes_that_parts_is_found_and_written_back(self):
        plants = [
            (g.README, "all 323 [release gates]", "all 300 [release gates]"),
            (g.README, "on one booted image; 3 have passed", "on one booted image; 2 have passed"),
            (g.NOTES, "today 3 of\n323 rows have passed", "today 2 of\n323 rows have passed"),
            (g.NOTES, "- Passed: 3 rows, S1", "- Passed: 2 rows, S1"),
            (g.NOTES, "The other 320 rows", "The other 321 rows"),
            (g.NOTES, "- 320 of 323 release rows", "- 321 of 323 release rows"),
        ]
        for path, good, bad in plants:
            with self.subTest(bad=bad):
                files, read = tree()
                self.assertIn(good, read(path))
                files[path] = read(path).replace(good, bad, 1)
                total, ids = g.count(read)
                wrong = g.check(read, total, ids)
                self.assertEqual([w[0] for w in wrong], [path], wrong)
                files.update(g.write(read, total, ids))
                self.assertIn(good, read(path))
                self.assertEqual(g.check(read, total, ids), [])

    def test_a_row_passed_the_notes_do_not_name_is_found_and_not_made_up(self):
        files, read = tree()
        files[g.NOTES] = read(g.NOTES).replace(" and A1 (", " and the std tests (", 1)
        total, ids = g.count(read)
        self.assertEqual(g.check(read, total, ids), [(g.NOTES, "no A1", "A1 named")])
        files.update(g.write(read, total, ids))
        self.assertEqual(len(g.check(read, total, ids)), 1, "a name is written by a person")

    def test_one_row_passed_reads_has_and_row(self):
        files, read = tree()
        files.update(g.write(read, 323, ["S1"]))
        self.assertIn("on one booted image; 1 has passed", read(g.README))
        self.assertIn("- Passed: 1 row, S1", read(g.NOTES))
        self.assertIn("The other 322 rows have not passed", read(g.NOTES))
        self.assertEqual(g.check(read, 323, ["S1"]), [])

    def test_the_command_fails_on_a_tree_that_parts_and_passes_on_this_one(self):
        run = subprocess.run([sys.executable, os.path.join(ROOT, "tools/nonos-gate-count"), "--check"],
                             capture_output=True, text=True)
        self.assertEqual(run.returncode, 0, run.stderr)
        self.assertIn("323 rows, 3 passed (S1, S3, A1)", run.stdout)


if __name__ == "__main__":
    unittest.main()
