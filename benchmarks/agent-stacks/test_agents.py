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
"""The grading half of CMP-AGT without a model: the suite is laid out as
bench-check reads it, the verdicts are read from what it prints, and the
table counts a project with no verdict as not passed. Goose reaches the
model with a placeholder key and a home of its own.

    python3 -m unittest benchmarks/agent-stacks/test_agents.py"""

import os
import random
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

import grade  # noqa: E402
import stack  # noqa: E402

AUTONOMY = os.path.normpath(os.path.join(HERE, "..", "autonomy"))


class Agents(unittest.TestCase):
    def test_suite_holds_the_sealed_tests_and_the_tree_as_reference(self):
        with tempfile.TemporaryDirectory() as d:
            trees = os.path.join(d, "trees", "01-roman-numerals", "src")
            os.makedirs(trees)
            with open(os.path.join(trees, "roman.py"), "w") as f:
                f.write("pass\n")
            suite = os.path.join(d, "suite")
            grade.layout(AUTONOMY, ["01-roman-numerals"], os.path.join(d, "trees"), suite)
            p = os.path.join(suite, "01-roman-numerals")
            self.assertTrue(os.path.isfile(os.path.join(p, "tests", "sealed", "test_roman.py")))
            self.assertTrue(os.path.isfile(os.path.join(p, "PROMPT")))
            self.assertTrue(os.path.isfile(os.path.join(suite, "reference", "01-roman-numerals", "src", "roman.py")))

    def test_verdicts_read_every_line_bench_check_prints(self):
        out = ("01-roman-numerals        reference passes bare fails\n"
               "02-slugify               reference fails bare fails\n"
               "1 projects are not fair\n")
        self.assertEqual(grade.verdicts(out), {"01-roman-numerals": True, "02-slugify": False})

    def test_any_output_gives_verdicts_only_from_whole_lines(self):
        rng = random.Random(0)
        pieces = ["p1", "p2", " reference ", "passes", "fails", " bare ", " ", "\n", "x"]
        for _ in range(2000):
            out = "".join(rng.choice(pieces) for _ in range(rng.randrange(16)))
            got = grade.verdicts(out)
            whole = [l for l in out.splitlines() if grade.VERDICT.match(l)]
            self.assertEqual(set(got), {grade.VERDICT.match(l)[1] for l in whole})
            grades = {p: "t1" for p in ("p1", "p2")}
            self.assertTrue(grade.table("s", grades, got, {}).startswith("| Stack |"))
        self.assertTrue(grade.table("s", {}, {}, {}).startswith("| Stack |"))

    def test_table_counts_a_missing_verdict_as_not_passed(self):
        t = grade.table("goose", {"a": "1", "b": "1", "c": "2"}, {"a": True}, {"a": 10.0, "b": 30.0, "c": 20.0})
        self.assertIn("| goose | 1 | 1 of 2 | 50.0% |", t)
        self.assertIn("| goose | 2 | 0 of 1 | 0.0% |", t)
        self.assertIn("| goose | all | 1 of 3 | 33.3% |", t)
        self.assertIn("Median seconds a project: 20 over 3 projects.", t)

    def test_projects_are_chosen_by_name_or_tier_and_typos_refused(self):
        bench = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "autonomy")
        tier2 = grade.projects(bench, tier="2")
        self.assertEqual(len(tier2), 10)
        self.assertTrue(all(p.startswith(("1", "20")) for p in tier2))
        self.assertEqual(grade.projects(bench, "02-slugify,01-roman-numerals"), ["01-roman-numerals", "02-slugify"])
        with self.assertRaises(SystemExit):
            grade.projects(bench, "01-roman-numeral")
        with self.assertRaises(SystemExit):
            grade.projects(bench, "01-roman-numerals", tier="5")

    def test_the_model_server_runs_on_the_threads_given(self):
        seen, saved = [], (stack.subprocess.Popen, stack.urllib.request.urlopen)

        class Ok:
            status = 200

        stack.subprocess.Popen = lambda argv, **kw: seen.append(argv) or "proc"
        stack.urllib.request.urlopen = lambda *a, **kw: Ok()
        try:
            self.assertEqual(stack.server("/bin/llama-server", "/m.gguf", 4096, None, threads=8), "proc")
        finally:
            stack.subprocess.Popen, stack.urllib.request.urlopen = saved
        argv = seen[0]
        self.assertEqual(argv[argv.index("-t") + 1], "8")

    def test_goose_gets_a_placeholder_key_and_its_own_home(self):
        e = stack.env("/h/p", "m.gguf")
        self.assertEqual((e["HOME"], e["OPENAI_API_KEY"]), ("/h/p", stack.PLACEHOLDER))
        self.assertEqual(e["OPENAI_HOST"], f"http://127.0.0.1:{stack.PORT}")


if __name__ == "__main__":
    unittest.main()
