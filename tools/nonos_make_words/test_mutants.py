# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Each rule of the words of make (mutants.json), broken in a copy of the
files make reads, must fail test_words.py; the unmutated copy must pass, and
a mutant that no longer applies exactly once fails too. The mutants run side
by side, each in a copy of its own."""

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
MUTANTS = json.loads((HERE / "mutants.json").read_text(encoding="utf-8"))
FILES = ("Makefile", "tools/nonos-make-words", "tools/nonos-make-help", "tools/nonos-python", "tools/nonos-need",
         "tools/nonos-config", "tools/nonos-own-image", "Cargo.toml")
TREES = ("mk", "tools/nonos_make_words", "tools/nonos_make_help", "tools/nonos_need", "tools/nonos_config",
         "tools/nonos_own_image")
LINKED = ("src", "userland", "nonos-mk", "tools/nix")


def copy(d):
    tree = Path(d)
    for rel in FILES:
        (tree / rel).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / rel, tree / rel)
    for rel in TREES:
        shutil.copytree(ROOT / rel, tree / rel, ignore=shutil.ignore_patterns("__pycache__"))
    for rel in LINKED:
        (tree / rel).symlink_to(ROOT / rel, target_is_directory=True)
    return tree


def suite(tree):
    try:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", "-f", "nonos_make_words.test_words"],
                              cwd=tree / "tools", stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                              stdin=subprocess.DEVNULL, check=False, timeout=300).returncode
    except subprocess.TimeoutExpired:
        return 1


def outcome(m):
    """stale, survived or killed, in a copy of its own."""
    with tempfile.TemporaryDirectory() as d:
        tree = copy(d)
        path = tree / m["file"]
        text = path.read_text(encoding="utf-8")
        if text.count(m["old"]) != 1:
            return "stale"
        path.write_text(text.replace(m["old"], m["new"]), encoding="utf-8")
        return "killed" if suite(tree) else "survived"


@unittest.skipUnless(shutil.which("make"), "the words are read by make")
class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_the_suite_kills_it(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(suite(copy(d)), 0, "the unmutated copy fails")
        with ThreadPoolExecutor(max_workers=8) as pool:
            got = dict(zip((m["name"] for m in MUTANTS), pool.map(outcome, MUTANTS)))
        self.assertEqual({n: o for n, o in got.items() if o != "killed"}, {}, "(stale or survived)")


if __name__ == "__main__":
    unittest.main()
