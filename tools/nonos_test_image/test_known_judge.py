# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""libc-test counts the cases it knows to fail on NONOS apart (XFAIL, `known K`
in its SUMMARY): the row passes with no FAIL and with its known failures
exactly the cases of the list it printed; a listed case that passed is a FAIL
of the run, and one listed and not failing so, or failing so and not listed,
fails the row. The summary parser of nonos_libc_compare reads the same line."""

import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_libc_compare import parse  # noqa: E402
from nonos_test_image import judge  # noqa: E402

HEAD = "KNOWN functional/vfork: no fork\nKNOWN functional/popen: no kill\n"


def run(*lines):
    return HEAD + "\n".join(lines) + "\n"


GOOD = run("RUN 0 a", "PASS a", "RUN 1 functional/vfork", "XFAIL functional/vfork (status 1): no fork",
           "RUN 2 functional/popen", "XFAIL functional/popen (status 1): no kill",
           "SUMMARY total 4 pass 1 fail 0 known 2 crash 0 timeout 0 skip 1")


class KnownJudge(unittest.TestCase):
    def test_known_failures_that_are_the_list_pass(self):
        self.assertIsNone(judge.summary(GOOD))

    def test_a_listed_case_that_passed_fails_the_row(self):
        text = run("RUN 0 a", "PASS a", "RUN 1 functional/vfork",
                   "FAIL functional/vfork (passed, but the known list says it fails: take it off the list)",
                   "RUN 2 functional/popen", "XFAIL functional/popen (status 1): no kill",
                   "SUMMARY total 4 pass 1 fail 1 known 1 crash 0 timeout 0 skip 1")
        self.assertIn("fail 1", judge.summary(text))

    def test_a_listed_case_that_did_not_fail_so_fails_the_row(self):
        text = GOOD.replace("XFAIL functional/popen (status 1): no kill\n", "")
        text = text.replace("known 2", "known 1").replace("skip 1", "skip 2")
        self.assertIn("listed and not failing so: functional/popen", judge.summary(text))

    def test_a_count_that_is_not_the_list_fails_the_row(self):
        text = GOOD.replace("known 2", "known 3").replace("total 4", "total 5")
        self.assertIn("the list names 2", judge.summary(text))

    def test_known_with_no_list_fails_the_row(self):
        self.assertIn("no known list", judge.summary(GOOD.replace(HEAD, "")))

    def test_the_parser_reads_known_apart(self):
        cases, summary = parse.report(GOOD)
        self.assertEqual(summary.counts, {"pass": 1, "fail": 0, "known": 2, "crash": 0, "timeout": 0, "skip": 1})
        self.assertEqual(cases["functional/vfork"], "known")
        self.assertEqual(cases["a"], "pass")

    def test_a_summary_without_known_reads_as_before(self):
        _, summary = parse.report("RUN 0 a\nPASS a\nSUMMARY total 1 pass 1 fail 0 crash 0 timeout 0 skip 0\n")
        self.assertEqual(summary.counts, {"pass": 1, "fail": 0, "crash": 0, "timeout": 0, "skip": 0})
        self.assertIsNone(judge.summary("SUMMARY total 1 pass 1 fail 0 crash 0 timeout 0 skip 0\n"))


class Runner(unittest.TestCase):
    def test_the_runner_counts_known_apart_and_fails_one_that_passes(self):
        text = (ROOT / "userland/nonos_musl/test/runner.c").read_text()
        self.assertIn('"SUMMARY total %d pass %d fail %d known %d crash %d timeout %d skip %d\\n"', text)
        self.assertIn("counts[C_KNOWN]++;", text)
        self.assertIn("take it off the list", text)
        self.assertIn("known_why(t_table[i].name)", text)
        session = (ROOT / "userland/nonos_musl/test/runner_session.h").read_text()
        resume = (ROOT / "userland/nonos_musl/test/runner_resume.h").read_text()
        self.assertIn("counts[C_KNOWN]);", session)
        self.assertIn("&counts[C_KNOWN]) == 7", resume)


if __name__ == "__main__":
    unittest.main()
