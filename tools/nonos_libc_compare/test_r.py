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
"""The records of the R runner (userland/nonos_r/suite/runner.c) read as
libc-test records do: a test file a name, the reason of a skip left out of
the name, a CRASH from a resume, BATCH lines left out, the serial label
[r-test], the Linux summary held to the verdicts under --suite r, and a
later boot that starts r-test at its case. The Linux records are the ones
userland/nonos_r/test/run.sh wrote."""

import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, parse, rounds
from nonos_libc_compare.suites import ROOT, SUITES

LINUX = (ROOT / "userland/nonos_r/test/r-test.expected").read_text()

NONOS = """[serial] [r-test] RUN 0 eval-etc.R
[serial] [r-test] BATCH ends after 0 eval-etc.R with status 0 in 9 s: run r-test resume
[serial] [r-test] PASS eval-etc.R (status 0, the same as its .Rout.save)
[serial] [r-test] RUN 1 simple-true.R
[serial] [r-test] CRASH simple-true.R (it ended the process or was stopped)
[serial] [r-test] RUN 2 arith-true.R
[serial] [r-test] FAIL arith-true.R (status 1)
[serial] [r-test] SKIP reg-tests-1a.R: starts cat by system: NONOS refuses the start (status 127), Linux runs it
[serial] [r-test] RUN 3 arith.R
"""


class R(unittest.TestCase):
    def test_the_linux_records_are_whole(self):
        verdicts, summary = parse.report(LINUX)
        self.assertEqual(summary.total, len(verdicts))
        self.assertEqual(summary.counts, {"pass": 43, "fail": 0, "crash": 0, "timeout": 0, "skip": 20})
        self.assertEqual(verdicts["reg-tests-1a.R"], "skip")
        self.assertEqual(verdicts["eval-etc.R"], "pass")
        self.assertNotIn("unfinished", verdicts.values())

    def test_records_read_as_verdicts(self):
        self.assertEqual(parse.verdicts(NONOS)[0], {
            "eval-etc.R": "pass",
            "simple-true.R": "crash",
            "arith-true.R": "fail",
            "reg-tests-1a.R": "skip",
            "arith.R": "unfinished",
        })

    def test_the_linux_summary_holds_and_the_report_names_the_suite(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            lin.write_text(LINUX)
            non.write_text(NONOS)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "r"]), 0)
            first = out.getvalue().splitlines()[0]
            self.assertTrue(first.startswith("r: NONOS 1 pass of 63, Linux 43; both pass 1; "), first)
            self.assertIn("  lost arith-true.R: fail", out.getvalue())
            lin.write_text(LINUX.replace("pass 43 fail 0", "pass 44 fail 0"))
            err = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "r"]), 1)
            self.assertIn("Linux R", err.getvalue())

    def test_a_later_boot_starts_r_test_at_its_case(self):
        r = SUITES["r"]
        out = rounds.steps(r, 20, 2)
        commands = [l for l in out if l.startswith("type:r-test")]
        self.assertEqual(commands, ["type:r-test 20", r.resume])
        self.assertEqual(out[-1], "ends:SUMMARY total|BATCH:900")


if __name__ == "__main__":
    unittest.main()
