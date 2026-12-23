# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Every checker of the self-test is listed, passes its passing run, and
passes none of its empty, failed and dead runs."""

import sys
import unittest

from nonos_bad_runs import checkers as ch

sys.path.insert(0, str(ch.ROOT / "nonos-ci"))


class Listed(unittest.TestCase):
    def test_every_checker_has_an_entry_and_every_entry_a_checker(self):
        listed = {c.where for c in ch.checkers()}
        found = ch.found()
        self.assertEqual(sorted(found - listed), [], "checkers with no empty, failed and dead runs")
        self.assertEqual(sorted(listed - found), [], "entries for no checker")

    def test_every_entry_has_each_run(self):
        for c in ch.checkers():
            self.assertEqual([k for k in ch.KINDS if k not in c.runs], [], c.name)

    def test_every_scope_of_the_attack_suite_and_every_case_of_the_replay_is_fed(self):
        from attack_suite import rules
        from nonos_kernel_replay import cases
        names = {c.name for c in ch.checkers()}
        for scope in rules.BOOTS:
            self.assertIn(f"attack suite, {scope}", names)
        for c in cases.CASES:
            self.assertIn(f"kernel replay, {c.name}", names)

    def test_the_rule_finds_a_new_checker(self):
        import tempfile
        from pathlib import Path
        with tempfile.TemporaryDirectory() as d:
            for pkg in ch.PACKAGES:
                (Path(d) / pkg).mkdir(parents=True)
            (Path(d) / ch.PACKAGES[0] / "lane.py").write_text("def verdict(log):\n    return True\n\n\ndef helper():\n    pass\n")
            (Path(d) / ch.PACKAGES[0] / "test_lane.py").write_text("def verdict(log):\n    pass\n")
            self.assertEqual(ch.found(d), {f"{ch.PACKAGES[0]}/lane.py:verdict"})


class Runs(unittest.TestCase):
    def test_each_checker_passes_its_passing_run(self):
        for c in ch.checkers():
            self.assertTrue(c.passes(c.runs["passing"]), c.name)

    def test_no_checker_passes_an_empty_a_failed_or_a_dead_run(self):
        passed = [(c.name, kind) for c in ch.checkers() for kind, run in c.runs.items()
                  if kind != "passing" and c.passes(run)]
        self.assertEqual(passed, [])

    def test_the_failed_and_dead_runs_are_not_the_passing_one(self):
        for c in ch.checkers():
            for kind in ("empty", "failed", "dead"):
                self.assertNotEqual(c.runs[kind], c.runs["passing"], (c.name, kind))


if __name__ == "__main__":
    unittest.main()
