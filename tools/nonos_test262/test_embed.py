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
"""The suite of QuickJS-ng inside the test262 runner, as the build lays it
down and the boot lane reads it: the table embed.py writes and the paths
it refuses, and the committed steps and Linux reference."""

import tempfile
import unittest
from pathlib import Path

from nonos_test262 import embed, parse, steps

HERE = Path(__file__).resolve().parents[2] / "userland/nonos_js/test262"


def tree(root):
    (root / "test/sub").mkdir(parents=True)
    (root / "tests.conf").write_text("[config]\ntestdir=test\n")
    (root / "test/a.js").write_text("1;\n")
    (root / "test/sub/b.js").write_text("2;\n")


class Embed(unittest.TestCase):
    def test_every_file_by_its_path_in_order(self):
        with tempfile.TemporaryDirectory() as d:
            tree(Path(d))
            self.assertEqual(embed.paths(d), ["test/a.js", "test/sub/b.js", "tests.conf"])
            c = embed.table(d)
            self.assertIn('{"test/sub/b.js", f1, 3},', c)
            self.assertIn("50,59,10,\n\t0};", c, "each array ends with a NUL that size leaves out")

    def test_a_path_the_writer_could_not_take_is_refused(self):
        for bad in ("a b.js", "x$.js"):
            with tempfile.TemporaryDirectory() as d:
                (Path(d) / bad).write_text("")
                with self.assertRaises(SystemExit):
                    embed.paths(d)
        with tempfile.TemporaryDirectory() as d, self.assertRaises(SystemExit):
            embed.paths(d)


class Lane(unittest.TestCase):
    def test_the_committed_steps_are_those_steps_prints(self):
        lines = [l for l in (HERE / "qjs.steps").read_text().splitlines() if not l.startswith("#")]
        self.assertEqual(lines, steps.steps(qjs=True))
        self.assertIn("type:test262 qjs", lines)

    def test_the_linux_reference_is_a_finished_run(self):
        failing, totals = parse.read((HERE / "qjs.expected").read_text())
        self.assertEqual((failing, totals["failed"]), (set(), 0))
        self.assertGreater(totals["tests"], 60)


if __name__ == "__main__":
    unittest.main()
