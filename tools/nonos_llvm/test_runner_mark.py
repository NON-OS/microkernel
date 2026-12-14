# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""cc-test mark (userland/nonos_llvm/cc/mark.c, adr/0006, the probe page):
each run prints its name, makes its one probe call, then the answer, and
makes no run directory, as the mark comes before the create of the run.
Any other word after mark is a usage error that calls nothing."""

import os
import tempfile
import unittest
from pathlib import Path

from nonos_llvm.runner_build import Harness


class Mark(Harness, unittest.TestCase):
    def calls(self, parent):
        path = Path(parent) / "probe.calls"
        return path.read_text().count("call\n") if path.exists() else 0

    def test_each_mark_makes_its_one_call_and_no_run(self):
        for word, answer in (("form", -1), ("sign", -22)):
            with tempfile.TemporaryDirectory() as parent:
                rc, out = self.run_in(parent, "mark", word)
                self.assertEqual((rc, out), (0, f"MARK {word}\nMARK answer {answer}\n"))
                self.assertEqual(self.calls(parent), 1)
                self.assertEqual(os.listdir(parent), ["probe.calls"], "no run made")

    def test_any_other_word_is_a_usage_error_that_calls_nothing(self):
        with tempfile.TemporaryDirectory() as parent:
            for words in (["mark"], ["mark", "both"], ["mark", "form", "sign"], ["mark", ""]):
                rc, out = self.run_in(parent, *words)
                self.assertEqual((rc, out), (2, "usage: cc-test mark form|sign\n"), words)
            self.assertEqual(os.listdir(parent), [])


if __name__ == "__main__":
    unittest.main()
