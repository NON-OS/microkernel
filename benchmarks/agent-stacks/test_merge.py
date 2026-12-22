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
"""Runs made apart joined into one CMP-AGT table: two tiers give the table
of one run over both, and runs that differ in a setting or share a project
are refused.

    python3 -m unittest benchmarks/agent-stacks/test_merge.py"""

import json
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import grade  # noqa: E402
import merge  # noqa: E402

FACTS = {"goose": "1.64.0", "model": "m.gguf", "llama.cpp": "00af635", "timeout s": 600, "max turns": 60,
         "context": 16384, "threads": 8, "commit": "c1702813f0", "date": "2026-12-22T19:00:00Z"}


def run(grades, passed, seconds, **facts):
    return {"facts": dict(FACTS, **facts), "grades": grades, "passed": passed, "seconds": seconds}


class Merge(unittest.TestCase):
    def test_two_tiers_make_the_table_of_one_run(self):
        t1 = run({"01-a": "1", "02-b": "1"}, {"01-a": True, "02-b": False}, {"01-a": 30.0, "02-b": 90.0})
        t2 = run({"11-c": "2"}, {"11-c": True}, {"11-c": 60.0})
        facts, table = merge.merge([t1, t2])
        whole = grade.table("goose", {"01-a": "1", "02-b": "1", "11-c": "2"},
                            {"01-a": True, "02-b": False, "11-c": True}, {"01-a": 30.0, "02-b": 90.0, "11-c": 60.0})
        self.assertEqual(table, whole)
        self.assertIn("| goose | all | 2 of 3 |", table)
        self.assertEqual(facts["threads"], 8)

    def test_runs_that_differ_or_overlap_are_refused(self):
        a = run({"01-a": "1"}, {}, {})
        with self.assertRaisesRegex(SystemExit, "timeout s"):
            merge.merge([a, run({"11-c": "2"}, {}, {}, **{"timeout s": 1800})])
        with self.assertRaisesRegex(SystemExit, "01-a is in two runs"):
            merge.merge([a, run({"01-a": "1"}, {}, {})])

    def test_a_saved_run_reads_back(self):
        with tempfile.TemporaryDirectory() as d:
            grade.save(d, FACTS, {"01-a": "1"}, {"01-a": True}, {"01-a": 30.0})
            with open(os.path.join(d, "verdicts.json")) as f:
                self.assertEqual(json.load(f)["passed"], {"01-a": True})


if __name__ == "__main__":
    unittest.main()
