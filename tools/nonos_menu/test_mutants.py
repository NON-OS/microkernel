# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Each rule of nonos_menu, broken (mutants.json), must fail the suite it names:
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
ROOT = HERE.parents[1]
MUTANTS = json.loads((HERE / "mutants.json").read_text(encoding="utf-8"))
SUITES = ("test_look", "test_machine", "test_facts", "test_hands", "test_screens", "test_terminal")
SPARED = ("target", ".git", ".nonos-keys", ".keys")


def copy(tree):
    """The checkout by links, with the package itself as files of its own."""
    for entry in ROOT.iterdir():
        if entry.name not in (*SPARED, "tools"):
            os.symlink(entry, tree / entry.name)
    (tree / "tools").mkdir()
    for entry in (ROOT / "tools").iterdir():
        if entry.name != HERE.name:
            os.symlink(entry, tree / "tools" / entry.name)
    shutil.copytree(HERE, tree / "tools" / HERE.name, ignore=shutil.ignore_patterns("__pycache__"))


def suite(tree, *names):
    try:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", "-f", *(f"nonos_menu.{s}" for s in names or SUITES)], cwd=tree / "tools",
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False, timeout=300).returncode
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
            copy(tree)
            self.assertEqual(suite(tree), 0, "the unmutated copy fails")
            stale, survivors = [], []
            for m in MUTANTS:
                path = tree / m["file"]
                text = path.read_text(encoding="utf-8")
                if text.count(m["old"]) != 1:
                    stale.append(m["name"])
                    continue
                path.write_text(text.replace(m["old"], m["new"]), encoding="utf-8")
                survivors += [m["name"]] if suite(tree, m["by"]) == 0 else []
                path.write_text(text, encoding="utf-8")
            self.assertEqual((stale, survivors), ([], []), "(no longer apply once, survive)")


if __name__ == "__main__":
    unittest.main()
