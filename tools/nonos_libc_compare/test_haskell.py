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
"""The records of the Haskell runner (userland/nonos_haskell/suite/runner.c)
read as libc-test records do: a test path a name, the reason of a skip
left out of the name, a CRASH from a resume, BATCH lines left out, the
serial label [haskell-test], the Linux summary held to the verdicts under
--suite haskell, and a later boot that starts haskell-test at its case.
The Linux records are the ones userland/nonos_haskell/suite/host.sh wrote."""

import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, parse, rounds
from nonos_libc_compare.suites import ROOT, SUITES

LINUX = (ROOT / "userland/nonos_haskell/test/haskell-test.expected").read_text()

NONOS = """[serial] [haskell-test] SKIP numeric/should_run/T1603.hs: the testsuite skips it
[serial] [haskell-test] RUN 0 numeric/should_run/arith001.hs
[serial] [haskell-test] PASS numeric/should_run/arith001.hs
[serial] [haskell-test] RUN 1 numeric/should_run/arith002.hs
[serial] [haskell-test] BATCH stops before 2 numeric/should_run/arith003.hs: run haskell-test resume
[serial] [haskell-test] RUN 2 numeric/should_run/arith003.hs
[serial] [haskell-test] CRASH numeric/should_run/arith003.hs (it ended the process or was stopped)
[serial] [haskell-test] RUN 85 concurrent/should_run/T7970.hs
[serial] [haskell-test] FAIL concurrent/should_run/T7970.hs (exit 1)
"""


class Haskell(unittest.TestCase):
    def test_the_linux_records_are_whole(self):
        verdicts, summary = parse.report(LINUX)
        self.assertEqual(summary.total, len(verdicts))
        self.assertEqual(summary.counts, {"pass": 210, "fail": 0, "crash": 0, "timeout": 0, "skip": 143})
        self.assertEqual(verdicts["numeric/should_run/T1603.hs"], "skip")
        self.assertEqual(verdicts["concurrent/should_run/T7970.hs"], "pass")
        self.assertNotIn("unfinished", verdicts.values())

    def test_records_read_as_verdicts(self):
        self.assertEqual(parse.verdicts(NONOS)[0], {
            "numeric/should_run/T1603.hs": "skip",
            "numeric/should_run/arith001.hs": "pass",
            "numeric/should_run/arith002.hs": "unfinished",
            "numeric/should_run/arith003.hs": "crash",
            "concurrent/should_run/T7970.hs": "fail",
        })

    def test_the_linux_summary_holds_and_the_report_names_the_suite(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            lin.write_text(LINUX)
            non.write_text(NONOS)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "haskell"]), 0)
            first = out.getvalue().splitlines()[0]
            self.assertTrue(first.startswith("haskell: NONOS 1 pass of 353, Linux 210; both pass 1; "), first)
            self.assertIn("  lost concurrent/should_run/T7970.hs: fail", out.getvalue())
            lin.write_text(LINUX.replace("pass 210 fail 0", "pass 211 fail 0"))
            err = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "haskell"]), 1)
            self.assertIn("Linux Haskell", err.getvalue())

    def test_a_later_boot_starts_haskell_test_at_its_case(self):
        haskell = SUITES["haskell"]
        out = rounds.steps(haskell, 120, 2)
        commands = [l for l in out if l.startswith("type:haskell-test")]
        self.assertEqual(commands, ["type:haskell-test 120", haskell.resume])
        self.assertEqual(out[-1], "ends:SUMMARY total|BATCH:900")


if __name__ == "__main__":
    unittest.main()
