# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What a row must have printed to pass: each kind of condition on what
passes and what does not, the summary line held to no failure and to counts
that add up, and conditions that cannot be judged refused."""

import random
import unittest

from nonos_test_image.judge import JudgeError, check, summary, verdict

GOOD = "SUMMARY total 10 pass 8 fail 0 crash 0 timeout 0 skip 2"


class Summary(unittest.TestCase):
    def test_a_suite_with_passes_and_no_failure_passes(self):
        self.assertIsNone(summary(GOOD))
        self.assertIsNone(summary("SUMMARY total 2 pass 2 fail 0"))

    def test_what_a_summary_must_not_say(self):
        for line, said in (("SUMMARY total 10 pass 0 fail 0 crash 0 timeout 0 skip 10", "no test passed"),
                           ("SUMMARY total 10 pass 9 fail 1 crash 0 timeout 0 skip 0", "fail 1"),
                           ("SUMMARY total 10 pass 9 fail 0 crash 1 timeout 0 skip 0", "crash 1"),
                           ("SUMMARY total 10 pass 9 fail 0 crash 0 timeout 1 skip 0", "timeout 1"),
                           ("SUMMARY total 10 pass 5 fail 0 crash 0 timeout 0 skip 0", "do not add up"),
                           ("SUMMARY total 10", "no pass and fail"),
                           ("SUMMARY total 10 pass 10", "no pass and fail"),
                           ("nothing at all", "no SUMMARY total line"),
                           ("", "no SUMMARY total line")):
            self.assertIn(said, summary(line) or "", line)

    def test_the_last_summary_is_the_one_read(self):
        self.assertIsNone(summary("SUMMARY total 1 pass 0 fail 1\n" + GOOD))
        self.assertIn("fail 1", summary(GOOD + "\nSUMMARY total 1 pass 0 fail 1"))

    def test_random_counts_pass_exactly_when_nothing_failed(self):
        rnd = random.Random(3)
        for _ in range(3000):
            c = {k: rnd.choice((0, 0, 1, 5)) for k in ("pass", "fail", "crash", "timeout", "skip")}
            total = sum(c.values()) + rnd.choice((0, 0, 0, 1))
            line = f"SUMMARY total {total} " + " ".join(f"{k} {v}" for k, v in c.items())
            ok = c["pass"] > 0 and not (c["fail"] or c["crash"] or c["timeout"]) and total == sum(c.values())
            self.assertEqual(summary(line) is None, ok, line)


class Verdict(unittest.TestCase):
    def test_every_condition_must_hold(self):
        text = "PASS a\nPASS b\n" + GOOD
        self.assertEqual(verdict(["line:PASS a", "line:PASS b", "summary", "none:FAIL", "regex:PASS [ab]"], text),
                         (True, ""))
        for conds, said in ((["line:PASS a", "line:PASS c"], "'PASS c' was not printed"),
                            (["summary", "none:PASS b"], "'PASS b' was printed"),
                            (["regex:FAIL [0-9]", "line:PASS a"], "nothing printed matches"),
                            (["line:PASS a", "summary"], None)):
            ok, why = verdict(conds, text)
            if said is None:
                self.assertTrue(ok, conds)
            else:
                self.assertFalse(ok, conds)
                self.assertIn(said, why)

    def test_empty_failed_and_dead_output_pass_nothing(self):
        for conds in (["summary"], ["line:hello: ok"], ["regex:Result: 0/[1-9][0-9]* errors"], ["none:FAIL", "line:x"]):
            self.assertFalse(verdict(conds, "")[0], conds)
            self.assertFalse(verdict(conds, "SUMMARY total 10 pass 0 fail 10 crash 0 timeout 0 skip 0\nFAIL x")[0])
        self.assertFalse(verdict([], GOOD)[0], "a row with nothing to judge passes nothing")

    def test_conditions_that_cannot_be_judged_are_refused(self):
        for bad in ("ok", "line:", "line", "none:", "regex:", "regex:(", "summary:x", "liner:x", ""):
            with self.assertRaises(JudgeError, msg=bad):
                check(bad)
        for good in ("summary", "line:x", "none:FAIL", "regex:a+"):
            check(good)


if __name__ == "__main__":
    unittest.main()
