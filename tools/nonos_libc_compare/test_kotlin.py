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
"""The records of the Kotlin runner (userland/nonos_kotlin/suite/KotlinTest.kt)
read as libc-test records do: a case name, the reason of a FAIL left out of
the name, a CRASH from a resume, BATCH lines left out, the serial label
[java-test] of the capsule that starts KotlinTest (a prediction until a
booted run shows it), the Linux summary held to the verdicts under --suite
kotlin, and a later boot that starts `java-test kotlin` at its case.
The Linux records are the ones userland/nonos_kotlin/build.sh wrote."""

import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, parse, rounds
from nonos_libc_compare.suites import KOTLIN, ROOT, SUITES

LINUX = (ROOT / "userland/nonos_kotlin/test/kotlin-test.expected").read_text()

NONOS = """[serial] [java-test] RUN 0 collections/list-transforms
[serial] [java-test] PASS collections/list-transforms
[serial] [java-test] BATCH stops before 1 collections/group-and-associate: run java-test kotlin resume
[serial] [java-test] RUN 1 collections/group-and-associate
[serial] [java-test] CRASH collections/group-and-associate (it ended the process or was stopped)
[serial] [java-test] RUN 2 collections/partition-chunk-window
[serial] [java-test] FAIL collections/partition-chunk-window (got <[]>, wanted <[6, 9, 12]>)
[serial] [java-test] RUN 3 collections/zip-unzip-flatten
"""


class Kotlin(unittest.TestCase):
    def test_the_linux_records_are_whole(self):
        verdicts, summary = parse.report(LINUX)
        self.assertEqual(summary.total, len(verdicts))
        self.assertEqual(summary.counts, {"pass": 98, "fail": 0, "crash": 0, "timeout": 0, "skip": 0})
        self.assertEqual(verdicts["threads/synchronized-counter"], "pass")
        self.assertEqual(verdicts["files/temp-files"], "pass")
        self.assertNotIn("unfinished", verdicts.values())

    def test_records_read_as_verdicts(self):
        self.assertEqual(parse.verdicts(NONOS)[0], {
            "collections/list-transforms": "pass",
            "collections/group-and-associate": "crash",
            "collections/partition-chunk-window": "fail",
            "collections/zip-unzip-flatten": "unfinished",
        })

    def test_the_linux_summary_holds_and_the_report_names_the_suite(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            lin.write_text(LINUX)
            non.write_text(NONOS)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "kotlin"]), 0)
            first = out.getvalue().splitlines()[0]
            self.assertTrue(first.startswith("kotlin: NONOS 1 pass of 98, Linux 98; both pass 1; "), first)
            self.assertIn("  lost collections/partition-chunk-window: fail", out.getvalue())
            lin.write_text(LINUX.replace("pass 98 fail 0", "pass 97 fail 0"))
            err = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "kotlin"]), 1)
            self.assertIn("Linux Kotlin", err.getvalue())

    def test_a_later_boot_starts_kotlin_test_at_its_case(self):
        kotlin = SUITES["kotlin"]
        out = rounds.steps(kotlin, 40, 2)
        commands = [l for l in out if l.startswith(f"type:{KOTLIN}")]
        self.assertEqual(commands, [f"type:{KOTLIN} 40", kotlin.resume])
        self.assertEqual(out[-1], "ends:SUMMARY total|BATCH:900")
        self.assertEqual(rounds.next_start([NONOS]), 4)


if __name__ == "__main__":
    unittest.main()
