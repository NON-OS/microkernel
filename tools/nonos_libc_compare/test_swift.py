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
"""The records of the Embedded Swift runner (userland/nonos_swift/suite/runner.c)
read as libc-test records do: a test file a name, the reason of a skip
left out of the name, a CRASH from a resume, BATCH lines left out, the
serial label [swift-embedded-test], the Linux summary held to the verdicts
under --suite swift, and a later boot that starts swift-embedded-test at
its case. The Linux records are the ones userland/nonos_swift/suite/host.sh
wrote."""

import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, parse, rounds
from nonos_libc_compare.suites import ROOT, SUITES

LINUX = (ROOT / "userland/nonos_swift/test/swift-embedded-test.expected").read_text()

NONOS = """[serial] [swift-embedded-test] SKIP dict-init.swift: it requires OS=macosx, which the build does not meet
[serial] [swift-embedded-test] RUN 0 array-builtins-exec.swift
[serial] [swift-embedded-test] PASS array-builtins-exec.swift
[serial] [swift-embedded-test] RUN 1 array-to-pointer.swift
[serial] [swift-embedded-test] BATCH stops before 2 arrays-enums.swift: run swift-embedded-test resume
[serial] [swift-embedded-test] CRASH array-to-pointer.swift (it ended the process or was stopped)
[serial] [swift-embedded-test] RUN 2 arrays-enums.swift
[serial] [swift-embedded-test] FAIL arrays-enums.swift (CHECK C not met: 42)
[serial] [swift-embedded-test] RUN 3 arrays.swift
"""


class Swift(unittest.TestCase):
    def test_the_linux_records_are_whole(self):
        verdicts, summary = parse.report(LINUX)
        self.assertEqual(summary.total, len(verdicts))
        self.assertEqual(summary.counts, {"pass": 75, "fail": 0, "crash": 0, "timeout": 0, "skip": 66})
        self.assertEqual(verdicts["dict-init.swift"], "skip")
        self.assertEqual(verdicts["classes.swift"], "pass")
        self.assertEqual(verdicts["runtime.swift#3"], "pass")
        self.assertNotIn("unfinished", verdicts.values())

    def test_records_read_as_verdicts(self):
        self.assertEqual(parse.verdicts(NONOS)[0], {
            "dict-init.swift": "skip",
            "array-builtins-exec.swift": "pass",
            "array-to-pointer.swift": "crash",
            "arrays-enums.swift": "fail",
            "arrays.swift": "unfinished",
        })

    def test_the_linux_summary_holds_and_the_report_names_the_suite(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            lin.write_text(LINUX)
            non.write_text(NONOS)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "swift"]), 0)
            first = out.getvalue().splitlines()[0]
            self.assertTrue(first.startswith("swift: NONOS 1 pass of 141, Linux 75; both pass 1; "), first)
            self.assertIn("  lost arrays-enums.swift: fail", out.getvalue())
            lin.write_text(LINUX.replace("pass 75 fail 0", "pass 76 fail 0"))
            err = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "swift"]), 1)
            self.assertIn("Linux Embedded Swift", err.getvalue())

    def test_a_later_boot_starts_swift_embedded_test_at_its_case(self):
        swift = SUITES["swift"]
        out = rounds.steps(swift, 20, 2)
        commands = [l for l in out if l.startswith("type:swift-embedded-test")]
        self.assertEqual(commands, ["type:swift-embedded-test 20", swift.resume])
        self.assertEqual(out[-1], "ends:SUMMARY total|BATCH:900")


if __name__ == "__main__":
    unittest.main()
