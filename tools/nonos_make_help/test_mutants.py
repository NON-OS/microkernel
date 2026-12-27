# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.

"""Each rule of the top-level targets make full, boot-full, image and gate,
and of the host they run on (mutants.json), broken in a copy of the files make
reads there, must fail test_targets.py or test_host.py; the unmutated copy must pass, and a mutant that no longer
applies exactly once fails too, so none rots into testing nothing."""

import json
import os
import queue
import shutil
import subprocess
import sys
import tempfile
import unittest
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
MUTANTS = json.loads((HERE / "mutants.json").read_text())
FILES = ("Makefile", "tools/nonos-make-help", "tools/nonos-make-words", "tools/nonos-python", "tools/nonos-need",
         "tools/nonos-own-image", "tools/nonos-config", "tools/nix/config.nix", "Cargo.toml")
SUITES = ("nonos_make_help.test_targets", "nonos_make_help.test_host")
TREES = ("mk", "tools/nonos_need", "tools/nonos_config", "tools/nonos_make_help", "tools/nonos_make_words",
         "tools/nonos_own_image", "tools/nonos_inspect", "tools/nonos_scope", "tools/nonos_menu",
         "tools/nonos_qwen_tier")
# Read by the checks of make image, never mutated.
LINKED = ("src", "userland", "nonos-mk")


def suite(tree: Path) -> int:
    try:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", "-f", *SUITES],
                              cwd=tree / "tools", stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                              check=False, timeout=300).returncode
    except subprocess.TimeoutExpired:
        return 1


def copy_of(tree: Path) -> Path:
    for rel in FILES:
        (tree / rel).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / rel, tree / rel)
    for rel in TREES:
        shutil.copytree(ROOT / rel, tree / rel, ignore=shutil.ignore_patterns("__pycache__"))
    for rel in LINKED:
        (tree / rel).symlink_to(ROOT / rel, target_is_directory=True)
    return tree


def verdict(m: dict, trees: queue.Queue) -> str:
    """"stale", "survives" or "killed", in a copy no other mutant uses meanwhile."""
    tree = trees.get()
    path = tree / m["file"]
    text = path.read_text()
    try:
        if text.count(m["old"]) != 1:
            return "stale"
        path.write_text(text.replace(m["old"], m["new"]))
        return "survives" if suite(tree) == 0 else "killed"
    finally:
        path.write_text(text)
        trees.put(tree)


@unittest.skipUnless(shutil.which("make"), "the targets are read by make")
class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_the_targets_suite_kills_it(self):
        with tempfile.TemporaryDirectory() as d:
            trees, wide = queue.Queue(), min(os.cpu_count() or 1, 8)
            for n in range(wide):
                trees.put(copy_of(Path(d, str(n))))
            self.assertEqual(suite(Path(d, "0")), 0, "the unmutated copy fails")
            with ThreadPoolExecutor(wide) as pool:
                got = dict(zip((m["name"] for m in MUTANTS), pool.map(lambda m: verdict(m, trees), MUTANTS)))
            self.assertEqual({n: v for n, v in got.items() if v != "killed"}, {})


if __name__ == "__main__":
    unittest.main()
