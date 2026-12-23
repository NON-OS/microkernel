# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Each rule of nonos_menu, broken (mutants.json), must fail its suites:
each mutant is applied to a copy of the package, whose unmutated copy must
pass, and a mutant that no longer applies exactly once fails too, so none
rots into testing nothing."""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
MUTANTS = json.loads((HERE / "mutants.json").read_text(encoding="utf-8"))
SUITES = ("nonos_menu.test_theme", "nonos_menu.test_pages", "nonos_menu.test_screens", "nonos_menu.test_machine.Reader",
          "nonos_menu.test_machine.Sticks", "nonos_menu.test_machine.Targets", "nonos_menu.test_terminal")
PACKAGES = ("nonos_config", "nonos_doctor", "nonos_make_help", "nonos_menu", "nonos_need", "nonos_own_image")


def suite(tree):
    try:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", "-f", *SUITES], cwd=tree / "tools",
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False, timeout=120).returncode
    except subprocess.TimeoutExpired:
        return 1


class Mutants(unittest.TestCase):
    def setUp(self):
        try:
            for fd in os.openpty():
                os.close(fd)
        except OSError:
            self.skipTest("no pseudo-terminal in this sandbox, so no suite that would see a broken one")

    def test_each_mutant_applies_once_and_the_suites_kill_it(self):
        with tempfile.TemporaryDirectory() as d:
            tree = Path(d)
            for package in PACKAGES:
                shutil.copytree(HERE.parent / package, tree / "tools" / package,
                                ignore=shutil.ignore_patterns("__pycache__"))
            shutil.copytree(HERE.parents[1] / "mk", tree / "mk")
            shutil.copy(HERE.parents[1] / "Makefile", tree)
            self.assertEqual(suite(tree), 0, "the unmutated copy fails")
            stale, survivors = [], []
            for m in MUTANTS:
                path = tree / m["file"]
                text = path.read_text(encoding="utf-8")
                if text.count(m["old"]) != 1:
                    stale.append(m["name"])
                    continue
                path.write_text(text.replace(m["old"], m["new"]), encoding="utf-8")
                survivors += [m["name"]] if suite(tree) == 0 else []
                path.write_text(text, encoding="utf-8")
            self.assertEqual((stale, survivors), ([], []), "(no longer apply once, survive)")


if __name__ == "__main__":
    unittest.main()
