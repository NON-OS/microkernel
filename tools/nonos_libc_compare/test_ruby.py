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
"""The records of the Ruby runner (userland/nonos_ruby/suite/driver.rb) read
as libc-test records do: a bootstrap assertion named FILE@LINE, a second
one at the same line FILE@LINE+2, a test/ruby file by its path, a TIMEOUT,
a CRASH from a resume, a SKIP with its reason, BATCH lines left out, the
serial label [ruby-test], and the Linux summary held to the verdicts under
--suite ruby. The records the runner check (suite/check.sh) holds the
runner to on Linux are read as well."""

import io
import tempfile
import unittest
from collections import Counter
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, parse
from nonos_libc_compare.suites import ROOT

CHECKED = (ROOT / "userland/nonos_ruby/suite/fixture/records.expected").read_text()

LINUX = """SKIP bootstraptest/test_fork.rb@3: forks a process
PASS bootstraptest/test_attr.rb@3
PASS bootstraptest/test_eval.rb@40
PASS bootstraptest/test_eval.rb@40+2
PASS bootstraptest/test_thread.rb@38
FAIL bootstraptest/test_literal.rb@70 ("" (expected "1"))
PASS test/ruby/test_array.rb (240 passed, 3 skipped)
PASS test/ruby/test_time_tz.rb (19 passed, 0 skipped)
SUMMARY total 8 pass 6 fail 1 crash 0 timeout 0 skip 1
"""

NONOS = """[serial] [ruby-test] SKIP bootstraptest/test_fork.rb@3: forks a process
[serial] [ruby-test] RUN 1 bootstraptest/test_attr.rb@3
[serial] [ruby-test] PASS bootstraptest/test_attr.rb@3
[serial] [ruby-test] RUN 2 bootstraptest/test_eval.rb@40
[serial] [ruby-test] PASS bootstraptest/test_eval.rb@40
[serial] [ruby-test] RUN 3 bootstraptest/test_eval.rb@40+2
[serial] [ruby-test] TIMEOUT bootstraptest/test_eval.rb@40+2 (not finished in 180 seconds)
[serial] [ruby-test] BATCH stops before 4 bootstraptest/test_thread.rb@38: run ruby-test resume
[serial] [ruby-test] RUN 4 bootstraptest/test_thread.rb@38
[serial] [ruby-test] CRASH bootstraptest/test_thread.rb@38 (it ended the process or was stopped)
[serial] [ruby-test] RUN 5 bootstraptest/test_literal.rb@70
[serial] [ruby-test] FAIL bootstraptest/test_literal.rb@70 ("" (expected "1"))
[serial] [ruby-test] RUN 6 test/ruby/test_array.rb
[serial] [ruby-test] PASS test/ruby/test_array.rb (240 passed, 3 skipped)
[serial] [ruby-test] RUN 7 test/ruby/test_time_tz.rb
"""


class Ruby(unittest.TestCase):
    def test_the_records_of_the_runner_check_read_as_verdicts(self):
        verdicts, summary = parse.report(CHECKED)
        self.assertIsNone(summary, "the last summary there is of a run started at case 24")
        self.assertEqual(len(verdicts), 27)
        self.assertEqual(Counter(verdicts.values()),
                         Counter({"pass": 17, "fail": 2, "crash": 1, "timeout": 3, "skip": 4}))
        self.assertEqual(verdicts["bootstraptest/test_a.rb@23+2"], "pass")
        self.assertEqual(verdicts["bootstraptest/test_a.rb@11"], "timeout")
        self.assertEqual(verdicts["bootstraptest/test_a.rb@26"], "crash")
        self.assertEqual(verdicts["bootstraptest/test_a.rb@12"], "skip")
        self.assertEqual(verdicts["test/ruby/test_b.rb"], "fail")
        self.assertEqual(verdicts["test/ruby/test_c.rb"], "pass")
        self.assertEqual(verdicts["bootstraptest/test_a.rb@28"], "pass")
        self.assertEqual(verdicts["bootstraptest/test_a.rb@29"], "pass")
        self.assertEqual(verdicts["test/ruby/test_d.rb"], "timeout")
        self.assertEqual(verdicts["test/ruby/test_e.rb"], "timeout")

    def test_records_read_as_verdicts(self):
        self.assertEqual(parse.verdicts(NONOS)[0], {
            "bootstraptest/test_fork.rb@3": "skip",
            "bootstraptest/test_attr.rb@3": "pass",
            "bootstraptest/test_eval.rb@40": "pass",
            "bootstraptest/test_eval.rb@40+2": "timeout",
            "bootstraptest/test_thread.rb@38": "crash",
            "bootstraptest/test_literal.rb@70": "fail",
            "test/ruby/test_array.rb": "pass",
            "test/ruby/test_time_tz.rb": "unfinished",
        })

    def test_the_linux_summary_holds_and_the_report_names_the_suite(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            lin.write_text(LINUX)
            non.write_text(NONOS)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "ruby"]), 0)
            first = out.getvalue().splitlines()[0]
            self.assertTrue(first.startswith("ruby: NONOS 3 pass of 8, Linux 6; both pass 3; "
                                             "pass on Linux and not on NONOS 3; "), first)
            self.assertIn("  lost bootstraptest/test_eval.rb@40+2: timeout", out.getvalue())
            self.assertIn("  lost bootstraptest/test_thread.rb@38: crash", out.getvalue())
            self.assertNotIn("lost bootstraptest/test_literal.rb@70", out.getvalue(), "it fails on Linux as well")
            lin.write_text(LINUX.replace("pass 6 fail 1", "pass 7 fail 0"))
            err = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "ruby"]), 1)
            self.assertIn("Linux Ruby", err.getvalue())


if __name__ == "__main__":
    unittest.main()
