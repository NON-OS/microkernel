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
"""Runner logs read as verdicts, and NONOS held against Linux: prefixes and
colour codes ignored, a resumed verdict kept over the line before it, a
the message of the test never read as a verdict, a started test with no verdict
unfinished, and the report counts and named losses."""

import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, compare, parse

LINUX = """SKIP src/functional/vfork: no vfork
RUN 0 src/functional/argv
PASS src/functional/argv
RUN 1 src/functional/pthread_cancel
PASS src/functional/pthread_cancel
RUN 2 src/regression/printf-fmt-n
FAIL src/regression/printf-fmt-n (status 1)
RUN 3 src/functional/strtod
PASS src/functional/strtod
SUMMARY total 5 pass 3 fail 1 crash 0 timeout 0 skip 1
"""

NONOS = """[serial] [libc-test] RUN 0 src/functional/argv
[libc-test] \x1b[32mPASS src/functional/argv\x1b[0m
[libc-test] RUN 1 src/functional/pthread_cancel
[libc-test] src/functional/pthread_cancel.c:40: wrong: FAIL here
EXIT 139
[libc-test] CRASH src/functional/pthread_cancel
[libc-test] RUN 2 src/regression/printf-fmt-n
[libc-test] PASS src/regression/printf-fmt-n
[libc-test] RUN 3 src/functional/strtod
"""


class Compare(unittest.TestCase):
    def test_a_log_reads_as_each_tests_last_verdict(self):
        v, total = parse.verdicts(NONOS)
        self.assertEqual(v, {"src/functional/argv": "pass", "src/functional/pthread_cancel": "crash",
                             "src/regression/printf-fmt-n": "pass", "src/functional/strtod": "unfinished"})
        self.assertIsNone(total)
        self.assertEqual(parse.verdicts(LINUX)[1], 5)
        self.assertEqual(parse.verdicts("FAIL a (timed out after 30 s)\n")[0], {"a": "timeout"})

    def test_unrelated_console_producers_cannot_add_suite_results(self):
        log = (
            "[SYSCALL-PROOF] PASS time-loop invalid-number invalid-pointer\n"
            "[serial] [kernel] RUN 1 self-check\n"
            "[serial] [libc-test] RUN 0 functional/socket\n"
            "[libc-test] FAIL functional/socket (status 5)\n"
            "SUMMARY total 1 pass 0 fail 1 crash 0 timeout 0 skip 0\n"
            "[kernel] SUMMARY total 2 pass 2 fail 0 crash 0 timeout 0 skip 0\n"
        )
        self.assertEqual(parse.verdicts(log), ({"functional/socket": "fail"}, 1))

    def test_regrtest_result_lines_read_as_verdicts(self):
        log = ("RUN 0 test_os\n[cpython] RESULT test_os PASS (code 0)\nRUN 1 test_socket\n"
               "RESULT test_socket HUNG (alive until the round ended)\nRESULT test_tk SKIP (NONOS: no Tk)\n"
               "RESULT test_x NO_TESTS (code 4)\nRESULT test_env ENV_CHANGED (code 3)\n")
        self.assertEqual(parse.verdicts(log)[0], {"test_os": "pass", "test_socket": "timeout", "test_tk": "skip",
                                                  "test_x": "skip", "test_env": "env_changed"})

    def test_nonos_is_held_against_linux_by_name(self):
        r = compare.compare(parse.verdicts(LINUX)[0], parse.verdicts(NONOS)[0])
        self.assertEqual(r["both_pass"], 1)
        self.assertEqual(r["lost"], [("src/functional/pthread_cancel", "crash"),
                                     ("src/functional/strtod", "unfinished")])
        self.assertEqual(r["gained"], ["src/regression/printf-fmt-n"])
        self.assertEqual(r["not_reached"], ["src/functional/vfork"])
        first = compare.lines(r)[0]
        self.assertIn("NONOS 2 pass of 5, Linux 3", first)

    def test_the_command_prints_the_counts_and_refuses_an_empty_log(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non, empty = (Path(d) / n for n in ("l", "n", "e"))
            lin.write_text(LINUX)
            non.write_text(NONOS)
            empty.write_text("boot noise\n")
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non)]), 0)
            self.assertTrue(out.getvalue().startswith("libc-test: NONOS 2 pass of 5"))
            self.assertEqual(cli.main([str(lin), str(empty)]), 1)

    def test_a_restarted_test_without_a_verdict_stays_unfinished(self):
        self.assertEqual(parse.verdicts("RUN 0 strings\nPASS strings\nRUN 0 strings\n")[0],
                         {"strings": "unfinished"})

    def test_the_command_refuses_a_linux_reference_without_terminal_verdicts(self):
        limits = {
            "empty": ("boot noise\n", "holds no test verdict"),
            "partial": ("PASS argv\nRUN 1 strtod\n", "Linux tests without a verdict: strtod"),
        }
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            non.write_text(NONOS)
            for name, (log, refusal) in limits.items():
                with self.subTest(name=name):
                    lin.write_text(log)
                    out, err = io.StringIO(), io.StringIO()
                    with redirect_stdout(out), redirect_stderr(err):
                        self.assertEqual(cli.main([str(lin), str(non)]), 1)
                    self.assertIn(refusal, err.getvalue())
                    self.assertEqual(out.getvalue(), "")


if __name__ == "__main__":
    unittest.main()
