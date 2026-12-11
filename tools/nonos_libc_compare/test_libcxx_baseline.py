# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""A libc++ comparison must use a complete Linux reference."""

from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from nonos_libc_compare import __main__ as cli

BATCH = "RUN 0 first\nPASS first\nBATCH stops before 1 second: run libcxx-test resume\n"
RESUME = "RUN 1 second\nPASS second\nSUMMARY total 2 pass 2 fail 0 crash 0 timeout 0 skip 0\n"
COMPLETE = BATCH + RESUME


def compare_logs(suite, linux, nonos):
    with TemporaryDirectory() as work:
        root = Path(work)
        (root / "linux").write_text(linux)
        (root / "nonos").write_text(nonos)
        out, err = StringIO(), StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            code = cli.main(["--suite", suite, str(root / "linux"), str(root / "nonos")])
    return code, out.getvalue(), err.getvalue()


class LibcxxBaseline(unittest.TestCase):
    suite = "libcxx-test"
    reference = "Linux libc++"

    def test_refuses_a_cleanly_stopped_linux_batch(self):
        invalid = (BATCH, COMPLETE + BATCH, BATCH + "SUMMARY total 1\n",
                   BATCH + "SUMMARY total 1 pass 1 fail 1 crash 0 timeout 0 skip 0\n",
                   COMPLETE + "[libcxx-test] SUMMARY total 2 pass\n")
        for log in invalid:
            with self.subTest(log=log):
                code, out, err = compare_logs(self.suite, log, BATCH)
                self.assertEqual(code, 1)
                self.assertEqual(out, "")
                self.assertIn(f"{self.reference} reference has no final summary", err)

    def test_refuses_a_linux_summary_with_named_verdicts_missing(self):
        code, out, err = compare_logs(self.suite, RESUME, BATCH)
        self.assertEqual(code, 1)
        self.assertEqual(out, "")
        self.assertIn(f"{self.reference} summary declares 2 tests but the log names 1", err)

    def test_refuses_a_summary_with_wrong_category_counts(self):
        false_footer = COMPLETE.replace("pass 2 fail 0", "pass 0 fail 2")
        code, out, err = compare_logs(self.suite, false_footer, BATCH)
        self.assertEqual(code, 1)
        self.assertEqual(out, "")
        self.assertIn("pass 2 != 0", err)
        self.assertIn("fail 0 != 2", err)

    def test_compares_partial_guest_results_against_a_completed_linux_run(self):
        code, out, err = compare_logs(self.suite, COMPLETE + "SUMMARY already complete in this boot\n", BATCH)
        self.assertEqual(code, 0)
        self.assertEqual(err, "")
        self.assertIn("NONOS 1 pass of 2, Linux 2", out)
        self.assertIn("not reached on NONOS 1", out)

    def test_a_resumed_reference_reconciles_every_category(self):
        linux = ("SKIP files: requires locale\nRUN 0 first\nPASS first\nRUN 1 fault\n"
                 "CRASH fault (its thread died)\nRUN 2 timeout\nFAIL timeout (timed out after 120 s)\n"
                 "RUN 3 wrong\nFAIL wrong (status 1)\n"
                 "SUMMARY total 5 pass 1 fail 1 crash 1 timeout 1 skip 1\n")
        code, out, err = compare_logs(self.suite, linux, BATCH)
        self.assertEqual(code, 0)
        self.assertEqual(err, "")
        self.assertIn("Linux crash 1, fail 1, pass 1, skip 1, timeout 1", out)


class LibcBaseline(LibcxxBaseline):
    suite = "libc-test"
    reference = "Linux libc-test"
