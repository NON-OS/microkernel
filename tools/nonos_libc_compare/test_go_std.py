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
"""The records of go-std (userland/nonos_go/std/runner) read as libc-test
records do: an import path a name, the reason of a skip left out of the
name, a CRASH from a resume, BATCH lines left out, the serial label
[go-std], the Linux summary of all batches held to the verdicts under
--suite go, and a later boot that starts go-std at its package. The Linux
records are the ones userland/nonos_go/std/host.sh wrote."""

import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, parse, rounds
from nonos_libc_compare.suites import ROOT, SUITES

LINUX = (ROOT / "userland/nonos_go/test/go-std.expected").read_text()
TOTAL = 259
COUNTS = {"pass": 194, "fail": 0, "crash": 0, "timeout": 0, "skip": 65}

NONOS = """[serial] [go-std] SKIP context: needs the network
[serial] [go-std] RUN 0 archive/tar
[serial] [go-std] PASS archive/tar (31 passed, 2 skipped)
[serial] [go-std] RUN 1 archive/zip
[serial] [go-std] BATCH stops before 2 bufio: run go-std resume
[serial] [go-std] RUN 2 bufio
[serial] [go-std] CRASH bufio (it ended the process or was stopped)
[serial] [go-std] RUN 3 bytes
[serial] [go-std] FAIL bytes (exit 1, 70 passed, 0 skipped, failed: TestGrow)
"""


class GoStd(unittest.TestCase):
    def test_the_linux_records_are_whole(self):
        verdicts, summary = parse.report(LINUX)
        self.assertEqual(summary.total, TOTAL)
        self.assertEqual(summary.total, len(verdicts))
        self.assertEqual(summary.counts, COUNTS)
        self.assertEqual(verdicts["context"], "skip")
        self.assertEqual(verdicts["archive/tar"], "pass")
        self.assertNotIn("unfinished", verdicts.values())

    def test_records_read_as_verdicts(self):
        self.assertEqual(parse.verdicts(NONOS)[0], {
            "context": "skip",
            "archive/tar": "pass",
            "archive/zip": "unfinished",
            "bufio": "crash",
            "bytes": "fail",
        })

    def test_a_batch_summary_and_its_replay_read_as_summaries(self):
        line = "[serial] [go-std] SUMMARY total 20 pass 19 fail 0 crash 1 timeout 0 skip 0 (batch 3)\n"
        self.assertEqual(parse.report(NONOS + line)[1].total, 20)
        replay = "[serial] [go-std] SUMMARY already complete in this boot (batch 3)\n"
        self.assertEqual(parse.report(NONOS + line + replay)[1].total, 20)

    def test_the_tail_of_a_failed_test_reads_as_no_verdict(self):
        tail = "[serial] [go-std]   | FAIL x (exit 1)\n[serial]   | --- FAIL: TestGrow (0.00s)\n"
        self.assertEqual(parse.verdicts(NONOS + tail)[0]["bytes"], "fail")
        self.assertNotIn("x", parse.verdicts(NONOS + tail)[0])

    def test_the_linux_summary_holds_and_the_report_names_the_suite(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            lin.write_text(LINUX)
            non.write_text(NONOS)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "go"]), 0)
            first = out.getvalue().splitlines()[0]
            want = f"go: NONOS 1 pass of {TOTAL}, Linux {COUNTS['pass']}; both pass 1; "
            self.assertTrue(first.startswith(want), first)
            self.assertIn("  lost bytes: fail", out.getvalue())
            lin.write_text(LINUX.replace("pass 194 fail 0", "pass 195 fail 0"))
            err = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "go"]), 1)
            self.assertIn("Linux Go std", err.getvalue())

    def test_a_later_boot_starts_go_std_at_its_package(self):
        go = SUITES["go"]
        out = rounds.steps(go, 40, 2)
        commands = [l for l in out if l.startswith("type:go-std")]
        self.assertEqual(commands, ["type:go-std 40", go.resume])
        self.assertEqual(out[-1], "ends:SUMMARY total|BATCH:900")


if __name__ == "__main__":
    unittest.main()
