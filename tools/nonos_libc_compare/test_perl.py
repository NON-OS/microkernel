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
"""The records of the Perl runner (userland/nonos_perl/suite/runner.c) read
as libc-test records do: a file of t/ a name, the count of tests of a pass
and the reason of a skip left out of the name, a CRASH from a resume, BATCH
lines left out, the serial label [perl-test], and the Linux summary held to
the verdicts under --suite perl. The Linux records are the ones
userland/nonos_perl/suite/host.sh wrote."""

import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, parse
from nonos_libc_compare.suites import ROOT

LINUX = (ROOT / "userland/nonos_perl/test/perl-test.expected").read_text()

NONOS = """[serial] [perl-test] SKIP op/fork.t: forks: NONOS has no fork
[serial] [perl-test] RUN 0 op/64bitint.t
[serial] [perl-test] PASS op/64bitint.t (425 tests)
[serial] [perl-test] RUN 1 op/aassign.t
[serial] [perl-test] BATCH stops before 2 op/anonconst.t: run perl-test resume
[serial] [perl-test] RUN 2 op/anonconst.t
[serial] [perl-test] CRASH op/anonconst.t (it ended the process or was stopped)
[serial] [perl-test] RUN 3 op/any_all.t
[serial] [perl-test] FAIL op/any_all.t (ok 23 of 24, exit 0, not ok 7 - any)
[serial] [perl-test] RUN 4 op/hash-rt85026.t
[serial] [perl-test] SKIP op/hash-rt85026.t: No 2 element chains; need a different initial HASH
"""


class Perl(unittest.TestCase):
    def test_the_linux_records_are_whole(self):
        verdicts, summary = parse.report(LINUX)
        self.assertEqual(summary.total, len(verdicts))
        self.assertEqual(summary.counts, {"pass": 177, "fail": 0, "crash": 0, "timeout": 0, "skip": 25})
        self.assertEqual(verdicts["op/fork.t"], "skip")
        self.assertEqual(verdicts["re/uniprops01.t"], "skip")
        self.assertEqual(verdicts["re/regexp.t"], "pass")
        self.assertNotIn("unfinished", verdicts.values())

    def test_records_read_as_verdicts(self):
        self.assertEqual(parse.verdicts(NONOS)[0], {
            "op/fork.t": "skip",
            "op/64bitint.t": "pass",
            "op/aassign.t": "unfinished",
            "op/anonconst.t": "crash",
            "op/any_all.t": "fail",
            "op/hash-rt85026.t": "skip",
        })

    def test_the_linux_summary_holds_and_the_report_names_the_suite(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            lin.write_text(LINUX)
            non.write_text(NONOS)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "perl"]), 0)
            first = out.getvalue().splitlines()[0]
            self.assertTrue(first.startswith("perl: NONOS 1 pass of 202, Linux 177; both pass 1; "), first)
            self.assertIn("  lost op/any_all.t: fail", out.getvalue())
            self.assertIn("  lost op/hash-rt85026.t: skip", out.getvalue(), "a skip is never a pass")
            lin.write_text(LINUX.replace("pass 177 fail 0", "pass 178 fail 0"))
            err = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "perl"]), 1)
            self.assertIn("Linux Perl", err.getvalue())


if __name__ == "__main__":
    unittest.main()
