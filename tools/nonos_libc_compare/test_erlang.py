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
"""The records of the Erlang runner (userland/nonos_erlang/suite/
erlang_test.erl) read as libc-test records do: SUITE/CASE and
SUITE/GROUP/CASE names, the reason of a skip left out of the name, a
CRASH from a resume, BATCH lines left out, the serial label
[erlang-test], the Linux summary held to the verdicts under --suite
erlang, and a later boot that starts erlang-test at its case. The Linux
records are the ones userland/nonos_erlang/suite/host.sh wrote."""

import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, parse, rounds
from nonos_libc_compare.suites import ROOT, SUITES

LINUX = (ROOT / "userland/nonos_erlang/test/erlang-test.expected").read_text()
TOTAL = 4250
COUNTS = {"pass": 2197, "fail": 37, "crash": 0, "timeout": 0, "skip": 2016}

NONOS = """[serial] [erlang-test] SKIP a_SUITE/long_timers: ends or restarts the emulator (erlang:halt/0)
[serial] [erlang-test] RUN 4 after_SUITE/t_after
[serial] [erlang-test] PASS after_SUITE/t_after
[serial] [erlang-test] RUN 5 after_SUITE/receive_after
[serial] [erlang-test] BATCH stops before 6 after_SUITE/receive_after_big: run erlang-test resume
[serial] [erlang-test] RUN 6 after_SUITE/receive_after_big
[serial] [erlang-test] CRASH after_SUITE/receive_after_big (it ended the emulator or was stopped)
[serial] [erlang-test] RUN 900 ets_SUITE/insert_list/t_insert_list_set
[serial] [erlang-test] TIMEOUT ets_SUITE/insert_list/t_insert_list_set (still running after 180 s)
"""


class Erlang(unittest.TestCase):
    def test_the_linux_records_are_whole(self):
        verdicts, summary = parse.report(LINUX)
        self.assertEqual(summary.total, len(verdicts))
        self.assertEqual(summary.counts, COUNTS)
        self.assertEqual(verdicts["a_SUITE/long_timers"], "skip")
        self.assertEqual(verdicts["after_SUITE/t_after"], "pass")
        self.assertEqual(verdicts["ets_SUITE/insert_list/t_insert_list_set"], "pass")
        self.assertNotIn("unfinished", verdicts.values())

    def test_records_read_as_verdicts(self):
        self.assertEqual(parse.verdicts(NONOS)[0], {
            "a_SUITE/long_timers": "skip",
            "after_SUITE/t_after": "pass",
            "after_SUITE/receive_after": "unfinished",
            "after_SUITE/receive_after_big": "crash",
            "ets_SUITE/insert_list/t_insert_list_set": "timeout",
        })

    def test_the_linux_summary_holds_and_the_report_names_the_suite(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            lin.write_text(LINUX)
            non.write_text(NONOS)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "erlang"]), 0)
            first = out.getvalue().splitlines()[0]
            self.assertTrue(first.startswith(f"erlang: NONOS 1 pass of {TOTAL}, Linux {COUNTS['pass']}; both pass 1; "),
                            first)
            self.assertIn("  lost ets_SUITE/insert_list/t_insert_list_set: timeout", out.getvalue())
            lin.write_text(LINUX.replace(f"pass {COUNTS['pass']} fail", f"pass {COUNTS['pass'] + 1} fail"))
            err = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "erlang"]), 1)
            self.assertIn("Linux Erlang/OTP", err.getvalue())

    def test_a_later_boot_starts_erlang_test_at_its_case(self):
        erlang = SUITES["erlang"]
        out = rounds.steps(erlang, 1200, 2)
        commands = [l for l in out if l.startswith("type:erlang-test")]
        self.assertEqual(commands, ["type:erlang-test 1200", erlang.resume])
        self.assertEqual(out[-1], "ends:SUMMARY total|BATCH:900")


if __name__ == "__main__":
    unittest.main()
