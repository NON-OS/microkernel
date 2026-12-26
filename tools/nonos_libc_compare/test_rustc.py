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
"""The records of rustc-test (userland/nonos_rustc/drive/runner.rs) read
as libc-test records do: a step a name, its reason left out of the name,
a step the process never finished read as unfinished (no run resumes, so
no CRASH line is written), the serial label [rustc-test], the Linux summary
held to the verdicts under --suite rustc, and a later boot that starts
rustc-test at its step in one fresh run. The Linux records are the ones
userland/nonos_rustc/test/host.sh wrote. The NONOS sample is the run a
build spawn refusal leaves: rustc compiles in the process, rust-lld and
cargo are not started (adr/0006-clang-lld-image-bound-rustc.md)."""

import io
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

from nonos_libc_compare import __main__ as cli, parse, rounds
from nonos_libc_compare.suites import ROOT, SUITES

LINUX = (ROOT / "userland/nonos_rustc/test/rustc-test.expected").read_text()

NONOS = """[serial] [rustc-test] RUN 0 hello.compile
[serial] [rustc-test] PASS hello.compile: an x86_64 relocatable object
[serial] [rustc-test] RUN 1 hello.link
[serial] [rustc-test] FAIL hello.link: rustc exited 1
[serial] [rustc-test] RUN 4 rg.vendor
[serial] [rustc-test] PASS rg.vendor: 53 packages, each at the checksum of Cargo.lock
[serial] [rustc-test] RUN 5 rg.build
"""


class Rustc(unittest.TestCase):
    def test_the_linux_records_are_whole(self):
        verdicts, summary = parse.report(LINUX)
        self.assertEqual(summary.total, len(verdicts))
        self.assertEqual(summary.counts, {"pass": 10, "fail": 0, "crash": 0, "timeout": 0, "skip": 0})
        self.assertEqual(verdicts["rg.count"], "pass")
        self.assertNotIn("unfinished", verdicts.values())

    def test_records_read_as_verdicts(self):
        self.assertEqual(parse.verdicts(NONOS)[0], {
            "hello.compile": "pass",
            "hello.link": "fail",
            "rg.vendor": "pass",
            "rg.build": "unfinished",
        })

    def test_the_linux_summary_holds_and_the_report_names_the_suite(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non = Path(d) / "linux", Path(d) / "nonos"
            lin.write_text(LINUX)
            non.write_text(NONOS)
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "rustc"]), 0)
            first = out.getvalue().splitlines()[0]
            self.assertTrue(first.startswith("rustc: NONOS 2 pass of 10, Linux 10; both pass 2; "), first)
            self.assertIn("  lost hello.link: fail", out.getvalue())
            lin.write_text(LINUX.replace("pass 10 fail 0", "pass 9 fail 0"))
            err = io.StringIO()
            with redirect_stdout(io.StringIO()), redirect_stderr(err):
                self.assertEqual(cli.main([str(lin), str(non), "--suite", "rustc"]), 1)
            self.assertIn("Linux rustc", err.getvalue())

    def test_the_whole_run_is_its_committed_steps(self):
        rustc = SUITES["rustc"]
        lines = rounds.lines_of(rustc)
        setup, one = rounds.split(lines, rustc.resume, 0)
        self.assertEqual(lines.count(rustc.resume), 1)
        self.assertEqual(rounds.steps(rustc, 0, 1), lines)
        self.assertEqual(one, ["type:rustc-test", "key:ret", "wait:1800", "shot:run-01"])
        self.assertFalse(any("resume" in l for l in lines))
        # Installed software allowed at Setup, or the kernel refuses what the run builds.
        review = lines.index("shot:review")
        self.assertEqual(lines[review - 5:review], ["then:[SETUP] screen 13 of 14: local software:300",
                                                  "key:down", "wait:2", "key:ret",
                                                  "then:[SETUP] screen 14 of 14: review:300"])

    def test_a_later_boot_starts_rustc_test_at_its_step(self):
        rustc = SUITES["rustc"]
        out = rounds.steps(rustc, 5, 1)
        commands = [l for l in out if l.startswith("type:rustc-test")]
        # The second run, run.links alone, follows the verdict of the first.
        self.assertEqual(commands, ["type:rustc-test 5", "type:rustc-test 9"])
        tail = ["until:SUMMARY total:1800", "type:rustc-test 9", "key:ret", "after:SUMMARY total:1800"]
        self.assertEqual(out[-4:], tail)
        with self.assertRaises(ValueError):
            rounds.steps(rustc, 5, 2)


if __name__ == "__main__":
    unittest.main()
