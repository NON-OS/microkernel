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
"""The records of the Elixir runner (userland/nonos_elixir/suite/
elixir_test.ex) read as libc-test records do: names that are paths of
test files, the counts of ExUnit after a name left out of it, the reason
of a skip left out of the name, a CRASH from a resume, BATCH lines left
out, the serial label [elixir-test], the Linux summary held to the
verdicts under --suite elixir, and a later boot that starts elixir-test at
its file. The Linux records are the ones userland/nonos_elixir/suite/
host.sh wrote."""

import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, parse, rounds
from nonos_libc_compare.suites import ROOT, SUITES

LINUX = (ROOT / "userland/nonos_elixir/test/elixir-test.expected").read_text()
TOTAL = 117
COUNTS = {"pass": 108, "fail": 8, "crash": 0, "timeout": 0, "skip": 1}

NONOS = """[serial] [elixir-test] RUN 0 access_test.exs
[serial] [elixir-test] PASS access_test.exs (85 tests, 0 excluded, 0 skipped)
[serial] [elixir-test] RUN 1 agent_test.exs
[serial] [elixir-test] BATCH stops before 2 application_test.exs: run elixir-test resume
[serial] [elixir-test] RUN 2 application_test.exs
[serial] [elixir-test] CRASH application_test.exs (it ended the emulator or was stopped)
[serial] [elixir-test] RUN 40 kernel/fn_test.exs
[serial] [elixir-test] FAIL kernel/fn_test.exs (1 of 21 tests failed: test capture)
[serial] [elixir-test] SKIP kernel/cli_test.exs: starts a program or a port (elixir, line 209)
[serial] [elixir-test] RUN 60 module/types/expr_test.exs
[serial] [elixir-test] TIMEOUT module/types/expr_test.exs (still running after 180 s)
"""


class Elixir(unittest.TestCase):
    def test_the_linux_records_are_whole(self):
        verdicts, summary = parse.report(LINUX)
        self.assertEqual(summary.total, len(verdicts))
        self.assertEqual(summary.counts, COUNTS)
        self.assertEqual(verdicts["kernel/cli_test.exs"], "skip")
        self.assertEqual(verdicts["access_test.exs"], "pass")
        self.assertEqual(verdicts["module/types/expr_test.exs"], "fail")
        self.assertNotIn("unfinished", verdicts.values())

    def test_records_read_as_verdicts(self):
        self.assertEqual(parse.verdicts(NONOS)[0], {
            "access_test.exs": "pass",
            "agent_test.exs": "unfinished",
            "application_test.exs": "crash",
            "kernel/fn_test.exs": "fail",
            "kernel/cli_test.exs": "skip",
            "module/types/expr_test.exs": "timeout",
        })

    def test_the_linux_summary_holds_and_the_report_names_the_suite(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            lin.write_text(LINUX)
            non.write_text(NONOS)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "elixir"]), 0)
            first = out.getvalue().splitlines()[0]
            self.assertTrue(first.startswith(f"elixir: NONOS 1 pass of {TOTAL}, Linux {COUNTS['pass']}; both pass 1; "),
                            first)
            self.assertIn("  lost kernel/fn_test.exs: fail", out.getvalue())
            lin.write_text(LINUX.replace(f"pass {COUNTS['pass']} fail", f"pass {COUNTS['pass'] + 1} fail"))
            err = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "elixir"]), 1)
            self.assertIn("Linux Elixir", err.getvalue())

    def test_a_later_boot_starts_elixir_test_at_its_file(self):
        elixir = SUITES["elixir"]
        out = rounds.steps(elixir, 60, 2)
        commands = [l for l in out if l.startswith("type:elixir-test")]
        self.assertEqual(commands, ["type:elixir-test 60", elixir.resume])
        self.assertEqual(out[-1], "ends:SUMMARY total|BATCH:900")


if __name__ == "__main__":
    unittest.main()
