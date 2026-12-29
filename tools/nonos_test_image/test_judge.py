# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What a row must have printed to pass: each kind of condition on what
passes and what does not, the summary line held to no failure and to counts
that add up, and conditions that cannot be judged refused."""

import random
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from nonos_test_image import judge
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

    def test_a_boot_line_is_read_from_the_boot_and_a_missing_one_fails(self):
        span, boot = "PASS a\n", "[AUDIO] up\n[AUDIO] output driver.usb_audio0\nPASS a\n"
        self.assertEqual(verdict(["line:PASS a", "boot:[AUDIO] output driver.usb_audio0"], span, boot), (True, ""))
        ok, why = verdict(["boot:[AUDIO] output driver.usb_audio0"], span, "[AUDIO] up\n[AUDIO] output driver.hda0\n")
        self.assertEqual((ok, why), (False, "'[AUDIO] output driver.usb_audio0' was not printed by the boot"))
        self.assertFalse(verdict(["boot:PASS a"], span)[0], "no boot log read holds no boot line")
        self.assertFalse(verdict(["line:[AUDIO] up"], span, boot)[0], "line: reads the row span alone")

    def test_empty_failed_and_dead_output_pass_nothing(self):
        for conds in (["summary"], ["line:hello: ok"], ["regex:Result: 0/[1-9][0-9]* errors"], ["none:FAIL", "line:x"]):
            self.assertFalse(verdict(conds, "")[0], conds)
            self.assertFalse(verdict(conds, "SUMMARY total 10 pass 0 fail 10 crash 0 timeout 0 skip 0\nFAIL x")[0])
        self.assertFalse(verdict([], GOOD)[0], "a row with nothing to judge passes nothing")

    def test_conditions_that_cannot_be_judged_are_refused(self):
        for bad in ("ok", "line:", "line", "none:", "regex:", "regex:(", "summary:x", "liner:x", "", "boot:", "boot",
                    "most:", "most:1", "most:1:", "most:0:x", "most:x:y", "most:-1:x", "most::x", "most:1.5:x"):
            with self.assertRaises(JudgeError, msg=bad):
                check(bad)
        for good in ("summary", "line:x", "boot:x", "none:FAIL", "regex:a+", "most:1:x", "most:12:a:b"):
            check(good)

    def test_most_holds_a_line_to_how_often_it_was_said(self):
        text = "[ACPI] power battery=no\nother\n[ACPI] power battery=no\n"
        self.assertEqual(verdict(["most:2:[ACPI] power battery=no"], text), (True, ""))
        ok, why = verdict(["most:1:[ACPI] power battery=no"], text)
        self.assertFalse(ok)
        self.assertIn("printed 2 times, more than 1", why)
        self.assertEqual(verdict(["most:1:never said"], text), (True, ""), "never said is at most once")
        self.assertEqual(verdict(["most:1:a:b"], "a:b\n"), (True, ""), "TEXT may hold a colon")
        self.assertFalse(verdict(["most:1:a:b"], "a:b a:b\n")[0])


REF = """SKIP big.lua: not run here
PASS a.lua
PASS b.lua
FAIL c.lua (c.lua:3: assertion failed!)
SUMMARY total 4 pass 2 fail 1 crash 0 timeout 0 skip 1
"""


class ThreadOrder(unittest.TestCase):
    """cpython-smoke: 7 from the thread, then 8, with only kernel lines,
    which share the serial, between them."""

    def pattern(self):
        import tomllib
        rows = tomllib.loads((Path(__file__).parent / "rows.toml").read_text())["row"]
        row = next(r for r in rows if r["id"] == "cpython-smoke")
        return next(c for c in row["pass"] if c.startswith("regex:(?m)^7"))

    def test_kernel_lines_between_still_pass(self):
        text = ("7\r\n[MUNMAP] pid=0x00DA name=thread size=0x4000 va=0x804C8000\r\n"
                "[MUNMAP] pid=0x00D9 name=tool.cpython size=0x23000 va=0x804D5000\r\n8\r\n")
        self.assertTrue(verdict([self.pattern()], text)[0])
        self.assertTrue(verdict([self.pattern()], "7\n8\n")[0])

    def test_any_other_line_or_order_fails(self):
        for text in ("7\nTraceback\n8\n", "8\n7\n", "7\n", "17\n8\n"):
            self.assertFalse(verdict([self.pattern()], text)[0], text)


class Expected(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        (Path(d.name) / "ref.expected").write_text(REF)
        (Path(d.name) / "empty.expected").write_text("PASS a.lua\n")
        (Path(d.name) / "none.pass").write_text("FAIL a.lua\nSKIP b.lua\nSUMMARY total 2 pass 0 fail 1 crash 0 timeout 0 skip 1\n")
        p = mock.patch.object(judge, "ROOT", Path(d.name))
        p.start()
        self.addCleanup(p.stop)

    def judged(self, run):
        return verdict(["expected:ref.expected"], "[lua-test] " + run.replace("\n", "\n[lua-test] "))

    def test_the_reference_run_passes_with_its_known_failure(self):
        self.assertEqual(self.judged(REF), (True, ""))

    def test_a_known_failure_that_passes_is_said_and_passes(self):
        mended = REF.replace("FAIL c.lua (c.lua:3: assertion failed!)", "PASS c.lua").replace("pass 2 fail 1", "pass 3 fail 0")
        self.assertEqual(self.judged(mended), (True, "passes now where ref.expected fails: c.lua"))

    def test_a_case_that_fails_where_the_reference_passes_fails(self):
        for word in ("FAIL", "CRASH", "TIMEOUT", "SKIP"):
            with self.subTest(word=word):
                run = REF.replace("PASS b.lua", f"{word} b.lua").replace("pass 2 fail 1", "pass 1 fail 2")
                ok, why = self.judged(run)
                self.assertFalse(ok)
                self.assertIn("1 cases fail that ref.expected does not: b.lua", why)

    def test_a_failure_the_reference_does_not_name_fails(self):
        run = REF.replace("SUMMARY total 4 pass 2 fail 1", "FAIL d.lua\nSUMMARY total 5 pass 2 fail 2")
        self.assertIn("d.lua fail", self.judged(run)[1])

    def test_a_shorter_or_unfinished_run_fails(self):
        self.assertIn("did not run: b.lua", self.judged(REF.replace("PASS b.lua\n", ""))[1])
        self.assertIn("counts 3 cases, the reference 4",
                      self.judged(REF.replace("PASS b.lua\n", "").replace("total 4 pass 2", "total 3 pass 1"))[1])
        self.assertEqual(self.judged(REF.replace("SUMMARY total 4 pass 2 fail 1 crash 0 timeout 0 skip 1\n", "")),
                         (False, "no complete SUMMARY line"))
        self.assertIn("b.lua unfinished", self.judged(REF.replace("PASS b.lua", "RUN 2 b.lua"))[1])
        self.assertFalse(verdict(["expected:ref.expected"], "")[0])

    def test_a_run_in_which_no_case_passed_fails_though_its_reference_passed_none(self):
        run = (Path(judge.ROOT) / "none.pass").read_text()
        self.assertEqual(verdict(["expected:none.pass"], run), (False, "no case passed"))

    def test_a_reference_that_cannot_be_read_is_refused(self):
        check("expected:ref.expected")
        for bad in ("expected:none.expected", "expected:empty.expected", "expected:"):
            with self.subTest(bad=bad), self.assertRaises(JudgeError):
                check(bad)


if __name__ == "__main__":
    unittest.main()
