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
"""run-test262 logs read and held together: error lines named from test/
on whatever the prefix, strict mode apart, an error the Result line landed
inside among them, the Result totals, the losses by name; a log with no
Result refused; and the tree digest, which any changed byte or name moves."""

import io
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

from nonos_libc_compare import rounds
from nonos_libc_compare.suites import SUITES
from nonos_test262 import __main__ as cli, compare, parse, steps, tree

LINUX = """test262/test/a/x.js:27: SyntaxError: no
test262/test/a/y.js:3: strict mode: TypeError: no
Result: 2/10 errors, 1 excluded, 3 skipped
"""
NONOS = """[js] /pkg/test262/test/a/x.js:27: SyntaxError: no
/pkg/test262/test/a/z.js:9: Test262Error: expected 1
/pkg/test262/test/a/y.js:3: TypeError: not strict this time
Result: 3/10 errors, 1 excluded, 3 skipped
"""


class Test262(unittest.TestCase):
    def test_a_log_reads_as_failing_names_and_totals(self):
        failing, totals = parse.read(LINUX)
        self.assertEqual(failing, {"test/a/x.js", "test/a/y.js [strict]"})
        self.assertEqual(totals, {"failed": 2, "tests": 10, "excluded": 1, "skipped": 3})
        self.assertEqual(parse.read(NONOS)[0], {"test/a/x.js", "test/a/z.js", "test/a/y.js"})
        self.assertEqual(parse.read("Result: 0/1 error\n")[1]["tests"], 1)

    def test_an_error_the_result_line_landed_inside_still_counts(self):
        spliced = ("test262/test/a/x.js:27: SyntaxError: no\n"
                   "test262/test/a/k.js:32: Test262Error: Actual [source, targetResult: 2/10 errors\n"
                   "-key] and expected [source]\n")
        failing, totals = parse.read(spliced)
        self.assertEqual(failing, {"test/a/x.js", "test/a/k.js"})
        self.assertEqual(totals["failed"], 2)

    def test_nonos_is_held_against_linux(self):
        r = compare.compare(parse.read(LINUX), parse.read(NONOS))
        self.assertEqual(r["passed"], {"nonos": 7, "linux": 8})
        self.assertEqual(r["lost"], ["test/a/y.js", "test/a/z.js"])
        self.assertEqual(r["gained"], ["test/a/y.js [strict]"])
        self.assertTrue(compare.lines(r)[0].startswith("test262: NONOS 7 pass of 10, Linux 8 of 10"))

    def test_the_command_refuses_an_unfinished_run(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non, cut = (Path(d) / n for n in ("l", "n", "c"))
            lin.write_text(LINUX)
            non.write_text(NONOS)
            cut.write_text(NONOS.rsplit("Result", 1)[0])
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main(["compare", str(lin), str(non)]), 0)
            self.assertIn("lost test/a/z.js", out.getvalue())
            self.assertEqual(cli.main(["compare", str(lin), str(cut)]), 1)

    def test_the_digest_moves_with_any_byte_or_name(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            (root / "harness").mkdir()
            (root / "test/a").mkdir(parents=True)
            (root / "harness/assert.js").write_text("ok")
            (root / "test/a/x.js").write_text("1")
            (root / "README").write_text("not in it")
            first = tree.digest(root)
            (root / "README").write_text("changed")
            self.assertEqual(tree.digest(root), first, "only harness/ and test/ count")
            (root / "test/a/x.js").write_text("2")
            second = tree.digest(root)
            self.assertNotEqual(second, first)
            (root / "test/a/x.js").rename(root / "test/a/w.js")
            self.assertNotEqual(tree.digest(root), second)

class Steps(unittest.TestCase):
    def test_setup_is_the_libc_test_walk_then_the_runner_on_the_drive(self):
        got = steps.steps()
        suite = SUITES["libc-test"]
        setup, _ = rounds.split(rounds.lines_of(suite), suite.resume)
        self.assertEqual(got[: len(setup)], setup)
        run = got[len(setup):]
        self.assertIn("type:test262 -c /pkg/test262.conf -d /pkg/test262/test", run)
        self.assertEqual(run[-2:], ["until:Result::14400", "shot:result"])
        self.assertEqual(sum(l.startswith("type:test262") for l in got), 1)


if __name__ == "__main__":
    unittest.main()
