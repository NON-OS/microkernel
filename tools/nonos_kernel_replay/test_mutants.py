# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Each rule of the kernel-replay lane (mutants.json), broken in a copy of it,
must fail its suite; the unmutated copy must pass, and a mutant that no
longer applies exactly once fails too, so none rots into testing nothing."""

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
MUTANTS = json.loads((HERE / "mutants.json").read_text())
TREES = ("tools/nonos_kernel_replay", "tools/nonos_image_twice", "tools/nonos_seal")
FILES = ("tools/nonos-kernel-replay",)
# Read by the test that holds words.py to the loader, never mutated.
LINKED = ("nonos-bootloader", "src")
SUITE = ("nonos_kernel_replay.test_footer", "nonos_kernel_replay.test_judge",
         "nonos_kernel_replay.test_walk", "nonos_kernel_replay.test_command")


def suite(tree):
    try:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", *SUITE], cwd=tree / "tools",
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=300).returncode
    except subprocess.TimeoutExpired:
        return 1


class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_the_suite_kills_it(self):
        with tempfile.TemporaryDirectory() as d:
            tree = Path(d)
            for rel in TREES:
                shutil.copytree(ROOT / rel, tree / rel, ignore=shutil.ignore_patterns("__pycache__"))
            for rel in FILES:
                shutil.copy2(ROOT / rel, tree / rel)
            for rel in LINKED:
                (tree / rel).symlink_to(ROOT / rel, target_is_directory=True)
            self.assertEqual(suite(tree), 0, "the unmutated copy fails")
            stale, survivors = [], []
            for m in MUTANTS:
                path = tree / m["file"]
                text = path.read_text()
                if text.count(m["old"]) != 1:
                    stale.append(m["name"])
                    continue
                path.write_text(text.replace(m["old"], m["new"]))
                survivors += [m["name"]] if suite(tree) == 0 else []
                path.write_text(text)
            self.assertEqual((stale, survivors), ([], []), "(no longer apply once, survive)")


if __name__ == "__main__":
    unittest.main()
