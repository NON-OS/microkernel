# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Each rule of nonos_scope, broken (mutants.json), must fail the suite it
names. Every mutant runs in a copy of its own, side by side; the unmutated
copy must pass, and a mutant that no longer applies exactly once fails too."""

import json
import os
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
SPARED = ("target", ".git")


def copy(tree):
    """The checkout by links, with this package as files of its own."""
    for entry in ROOT.iterdir():
        if entry.name not in (*SPARED, "tools"):
            os.symlink(entry, tree / entry.name)
    (tree / "tools").mkdir()
    for entry in (ROOT / "tools").iterdir():
        if entry.name != HERE.name:
            os.symlink(entry, tree / "tools" / entry.name)
    shutil.copytree(HERE, tree / "tools" / HERE.name, ignore=shutil.ignore_patterns("__pycache__"))


def suite(tree, name):
    try:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", "-f", f"{HERE.name}.{name}"], cwd=tree / "tools",
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False, timeout=120).returncode
    except subprocess.TimeoutExpired:
        return 1


def one(m):
    """'stale', 'survives' or '' for a mutant, in a copy of its own."""
    with tempfile.TemporaryDirectory() as d:
        tree = Path(d)
        copy(tree)
        path = tree / m["file"]
        text = path.read_text(encoding="utf-8")
        if text.count(m["old"]) != 1:
            return "stale"
        path.write_text(text.replace(m["old"], m["new"]), encoding="utf-8")
        return "survives" if suite(tree, m["by"]) == 0 else ""


class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_its_suite_kills_it(self):
        with tempfile.TemporaryDirectory() as d:
            copy(Path(d))
            for name in sorted({m["by"] for m in MUTANTS}):
                self.assertEqual(suite(Path(d), name), 0, f"the unmutated copy fails {name}")
        with ThreadPoolExecutor(max_workers=os.cpu_count() or 2) as pool:
            got = dict(zip((m["name"] for m in MUTANTS), pool.map(one, MUTANTS)))
        self.assertEqual({k: v for k, v in got.items() if v}, {}, "(no longer apply once, survive)")


if __name__ == "__main__":
    unittest.main()
