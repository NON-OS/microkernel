# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A boot read by the words of words.py: each word is still what the loader
and the kernel write, a control passes only when the kernel ran, and a case
only when its own check refused it. Empty, failed and dead boots pass
nothing."""

import re
import unittest
from pathlib import Path

from nonos_kernel_replay import cases, judge, words

ROOT = Path(__file__).resolve().parents[2]
LOADER = ROOT / "nonos-bootloader" / "src"


def sources(top):
    return "\n".join(p.read_text(errors="replace") for p in sorted(top.rglob("*.rs")))


class TheWordsAreTheLoaders(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.loader, cls.kernel = sources(LOADER), sources(ROOT / "src" / "kernel_core")

    def test_each_refusal_is_a_reason_fatal_reset_is_given(self):
        reset = (LOADER / "boot/util/reset.rs").read_text()
        self.assertIn('cstr16!("\\r\\n[FATAL] ")', reset, "fatal_reset no longer writes [FATAL] before its reason")
        for key, line in words.REFUSED.items():
            reason = line.removeprefix("[FATAL] ")
            self.assertRegex(self.loader, r'fatal_reset\(\s*st,\s*"' + re.escape(reason) + '"', key)

    def test_the_kernel_line_and_the_notes_are_written(self):
        tag, msg = re.fullmatch(r"\[(\w+)\] (.+)", words.BOOTED).groups()
        self.assertIn(f'boot_log::ok("{tag}", "{msg}")', self.kernel)
        self.assertIn(words.BYPASSED, (LOADER / "entry/mode.rs").read_text())
        self.assertIn(words.NO_FLOOR, (LOADER / "boot/crypto/rollback/floor.rs").read_text())

    def test_every_case_names_a_refusal_of_the_table(self):
        for c in cases.CASES:
            self.assertIn(c.refused, words.REFUSED, c.name)
        self.assertEqual(len({c.name for c in cases.CASES}), len(cases.CASES))


BOOTED = f"[INFO] rollback: floor 7 index 7\r\n{words.BOOTED}\r\n"


class Control(unittest.TestCase):
    def test_the_kernel_ran_and_nothing_was_refused(self):
        self.assertEqual(judge.control(BOOTED), (True, "the kernel ran"))

    def test_empty_failed_dead_and_bypassed_controls_pass_nothing(self):
        for log, said in (("", "nothing on serial"), ("  \r\n", "nothing on serial"),
                          ("BdsDxe: failed to load Boot0001\r\n", "never ran"),
                          (f"{words.REFUSED['signature']}\r\n", "was refused"),
                          (f"{words.REFUSED['signature']}\r\n{words.BOOTED}\r\n", "was refused"),
                          (f"[WARN] {words.BYPASSED}\r\n{words.BOOTED}\r\n", "development mode")):
            ok, why = judge.control(log)
            self.assertFalse(ok, log)
            self.assertIn(said, why)


class Case(unittest.TestCase):
    def test_each_case_passes_on_its_own_refusal_alone(self):
        for c in cases.CASES:
            want = words.REFUSED[c.refused]
            self.assertEqual(judge.case(c, f"x\r\n{want}\r\nSystem will restart...\r\n{want}\r\n"),
                             (True, f"refused: {want}"), c.name)
            for other in set(words.REFUSED.values()) - {want}:
                ok, why = judge.case(c, f"{other}\r\n")
                self.assertFalse(ok, (c.name, other))
                self.assertIn("not only", why)
                self.assertFalse(judge.case(c, f"{want}\r\n{other}\r\n")[0], (c.name, other))

    def test_empty_failed_dead_booted_and_bypassed_cases_pass_nothing(self):
        for c in cases.CASES:
            want = words.REFUSED[c.refused]
            for log, said in (("", "nothing on serial"), ("BdsDxe: failed to load Boot0001\r\n", "neither"),
                              (BOOTED, "the kernel ran"), (f"{want}\r\n{words.BOOTED}\r\n", "the kernel ran"),
                              (f"[WARN] {words.BYPASSED}\r\n{want}\r\n", "development mode"),
                              (want.replace("[FATAL] ", "[ERROR] fatal: ") + "\r\n", "neither")):
                ok, why = judge.case(c, log)
                self.assertFalse(ok, (c.name, log))
                self.assertIn(said, why)

    def test_an_older_kernel_that_booted_with_the_floor_off_says_so(self):
        older = cases.named("older-index")
        ok, why = judge.case(older, f"[INFO] rollback: {words.NO_FLOOR}\r\n{words.BOOTED}\r\n")
        self.assertFalse(ok)
        self.assertIn(words.NO_FLOOR, why)
        self.assertNotIn(words.NO_FLOOR, judge.case(cases.named("wrong-proof"), f"{words.NO_FLOOR}\r\n")[1])


if __name__ == "__main__":
    unittest.main()
