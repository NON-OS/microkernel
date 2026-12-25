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
"""The records of the Java runner (userland/nonos_java/suite/JavaTest.java)
read as libc-test records do: a case name with its jtreg path, the note
of a pass and the reason of a FAIL left out of the name, a CRASH from a
resume, BATCH lines left out, the serial label [java-test], the Linux
summary held to the verdicts under --suite java, and a later boot that
starts java-test at its case. The Linux records are the ones
userland/nonos_java/suite/host.sh wrote."""

import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, parse, rounds
from nonos_libc_compare.suites import ROOT, SUITES

LINUX = (ROOT / "userland/nonos_java/test/java-test.expected").read_text()
WALK = "jtreg/java/lang/StackWalker/WalkFunction.java"
WAIT = "jtreg/java/lang/Thread/virtual/stress/TimedWaitALot.java#1"

NONOS = f"""[serial] [java-test] RUN 0 version
[serial] [java-test] PASS version (OpenJDK 64-Bit Zero VM, interpreted mode)
[serial] [java-test] RUN 1 hello
[serial] [java-test] PASS hello
[serial] [java-test] RUN 2 {WALK}
[serial] [java-test] BATCH stops before 3 {WAIT}: run java-test resume
[serial] [java-test] RUN 3 {WAIT}
[serial] [java-test] CRASH {WAIT} (it ended the process or was stopped)
[serial] [java-test] RUN 4 jtreg/java/util/regex/NamedGroupsTests.java
[serial] [java-test] FAIL jtreg/java/util/regex/NamedGroupsTests.java (exit status 1)
"""


class Java(unittest.TestCase):
    def test_the_linux_records_are_whole(self):
        verdicts, summary = parse.report(LINUX)
        self.assertEqual(summary.total, len(verdicts))
        self.assertEqual(summary.counts, {"pass": 75, "fail": 0, "crash": 0, "timeout": 0, "skip": 0})
        self.assertEqual(verdicts["version"], "pass")
        self.assertEqual(verdicts[WAIT], "pass")
        self.assertNotIn("unfinished", verdicts.values())

    def test_records_read_as_verdicts(self):
        self.assertEqual(parse.verdicts(NONOS)[0], {
            "version": "pass",
            "hello": "pass",
            WALK: "unfinished",
            WAIT: "crash",
            "jtreg/java/util/regex/NamedGroupsTests.java": "fail",
        })

    def test_the_linux_summary_holds_and_the_report_names_the_suite(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            lin.write_text(LINUX)
            non.write_text(NONOS)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "java"]), 0)
            first = out.getvalue().splitlines()[0]
            self.assertTrue(first.startswith("java: NONOS 2 pass of 75, Linux 75; both pass 2; "), first)
            self.assertIn("  lost jtreg/java/util/regex/NamedGroupsTests.java: fail", out.getvalue())
            lin.write_text(LINUX.replace("pass 75 fail 0", "pass 76 fail 0"))
            err = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "java"]), 1)
            self.assertIn("Linux Java", err.getvalue())

    def test_a_later_boot_starts_java_test_at_its_case(self):
        java = SUITES["java"]
        out = rounds.steps(java, 40, 2)
        commands = [l for l in out if l.startswith("type:java-test")]
        self.assertEqual(commands, ["type:java-test 40", java.resume])
        self.assertEqual(out[-1], "ends:SUMMARY total|BATCH:1800")


if __name__ == "__main__":
    unittest.main()
