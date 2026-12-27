# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Each rule of nonos_config, broken (mutants.json), must fail its suites:
each mutant is applied to a copy of the package, whose unmutated copy must
pass, and a mutant that no longer applies exactly once fails too, so none
rots into testing nothing."""

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
MUTANTS = json.loads((HERE / "mutants.json").read_text(encoding="utf-8"))
SUITES = ("nonos_config.test_choice", "nonos_config.test_cli", "nonos_config.test_protection",
          "nonos_config.test_full", "nonos_config.test_programs")


def suite(tree):
    try:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", "-f", *SUITES], cwd=tree / "tools",
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False, timeout=120).returncode
    except subprocess.TimeoutExpired:
        return 1


class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_the_suites_kill_it(self):
        with tempfile.TemporaryDirectory() as d:
            tree = Path(d)
            # The profiles, the capsules and Cargo.toml of the checkout, for the suite that reads them.
            for name in ("Cargo.toml", "VERSION", "abi", "userland", "src", "mk", "nonos-mk", "docs"):
                (tree / name).symlink_to(HERE.parents[1] / name)
            (tree / "tools").mkdir()
            (tree / "tools" / "nix").symlink_to(HERE.parent / "nix")
            # The tool whose regen test_programs runs on a copy of its own.
            (tree / "tools" / "nonos-app").symlink_to(HERE.parent / "nonos-app")
            for package in ("nonos_config", "nonos_own_image", "nonos_preflight"):
                shutil.copytree(HERE.parent / package, tree / "tools" / package,
                                ignore=shutil.ignore_patterns("__pycache__"))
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
