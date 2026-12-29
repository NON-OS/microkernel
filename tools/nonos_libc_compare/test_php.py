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
"""The records of the PHP runner (userland/nonos_php/suite/runner.c) read
as libc-test records do: a .phpt without its suffix a name, the reason of
a skip left out of the name, a CRASH from a resume, BATCH lines left out,
the serial label [php-test], the Linux summary held to the verdicts under
--suite php, a later boot that starts php-test at its case, and the rounds
of the steps file long enough to reach the last case. The Linux records are
the ones userland/nonos_php/suite/host.sh wrote."""

import io
import re
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, parse, rounds
from nonos_libc_compare.suites import ROOT, SUITES

LINUX = (ROOT / "userland/nonos_php/test/php-test.expected").read_text()
RUNNER = (ROOT / "userland/nonos_php/suite/runner.c").read_text()
# Boot 033 ran 2263 cases in 6 batches of 240 s.
# The slowest booted pace measured: a shared boot of run 52533626407
# reached case 5711 in 6 batches of BATCH_SECONDS, after hours of other rows.
BOOTED_PER_SECOND = 5711 / (6 * 1080)

NONOS = """[serial] [php-test] SKIP Zend/tests/assert/expect_015: starts another process
[serial] [php-test] RUN 0 Zend/tests/001
[serial] [php-test] PASS Zend/tests/001
[serial] [php-test] RUN 1 Zend/tests/002
[serial] [php-test] BATCH stops before 2 Zend/tests/003: run php-test resume
[serial] [php-test] RUN 2 Zend/tests/003
[serial] [php-test] CRASH Zend/tests/003 (it ended the process or was stopped)
[serial] [php-test] RUN 3 Zend/tests/004
[serial] [php-test] FAIL Zend/tests/004 (the output differs from EXPECT at line 1)
[serial] [php-test] RUN 4 Zend/tests/bug46701
[serial] [php-test] SKIP Zend/tests/bug46701: this test is for 32bit platforms only
"""


class Php(unittest.TestCase):
    def test_the_linux_records_are_whole(self):
        verdicts, summary = parse.report(LINUX)
        self.assertEqual(summary.total, len(verdicts))
        self.assertEqual(summary.counts, {"pass": 6840, "fail": 0, "crash": 0, "timeout": 0, "skip": 280})
        self.assertEqual(verdicts["Zend/tests/assert/expect_015"], "skip")
        self.assertEqual(verdicts["Zend/tests/bug46701"], "skip")
        self.assertEqual(verdicts["ext/standard/tests/strings/sprintf_variation1"], "pass")
        self.assertNotIn("unfinished", verdicts.values())

    def test_records_read_as_verdicts(self):
        self.assertEqual(parse.verdicts(NONOS)[0], {
            "Zend/tests/assert/expect_015": "skip",
            "Zend/tests/001": "pass",
            "Zend/tests/002": "unfinished",
            "Zend/tests/003": "crash",
            "Zend/tests/004": "fail",
            "Zend/tests/bug46701": "skip",
        })

    def test_the_linux_summary_holds_and_the_report_names_the_suite(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            lin.write_text(LINUX)
            non.write_text(NONOS)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "php"]), 0)
            first = out.getvalue().splitlines()[0]
            self.assertTrue(first.startswith("php: NONOS 1 pass of 7120, Linux 6840; both pass 1; "), first)
            self.assertIn("  lost Zend/tests/004: fail", out.getvalue())
            lin.write_text(LINUX.replace("pass 6840 fail 0", "pass 6841 fail 0"))
            err = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "php"]), 1)
            self.assertIn("Linux PHP", err.getvalue())

    def test_a_later_boot_starts_php_test_at_its_case(self):
        php = SUITES["php"]
        out = rounds.steps(php, 3200, 2)
        commands = [l for l in out if l.startswith("type:php-test")]
        self.assertEqual(commands, ["type:php-test 3200", php.resume])
        self.assertEqual(out[-1], "ends:SUMMARY total|BATCH:900")

    def test_one_boot_reaches_the_last_case(self):
        php = SUITES["php"]
        lines = rounds.lines_of(php)
        batch = int(re.search(r"#define BATCH_SECONDS (\d+)", RUNNER)[1])
        total = int(re.search(r"^SUMMARY total (\d+)", LINUX, re.M)[1])
        reach = lines.count(php.resume) * batch * BOOTED_PER_SECOND
        self.assertGreater(reach, 1.2 * total, f"the rounds reach case {reach:.0f} of {total}")
        waits = [int(lines[i + 2].rsplit(":", 1)[1]) for i, l in enumerate(lines) if l == php.resume]
        self.assertTrue(all(w >= batch + 60 for w in waits), f"a round ends before its batch: {waits}")


if __name__ == "__main__":
    unittest.main()
