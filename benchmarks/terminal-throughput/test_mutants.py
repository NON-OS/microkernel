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
"""Each rule of the throughput workloads and ranks, broken (mutants.json),
must fail `cargo test` of this crate. Each mutant is applied to a copy of
the crate, beside the terminal core it builds on, whose unmutated form
must pass, and a mutant that no longer applies exactly once fails too,
so none rots into testing nothing. The copy and its build stay under
target/mutants, so a later run builds only what a mutant changed.

    python3 -m unittest benchmarks/terminal-throughput/test_mutants.py"""

import json
import os
import shutil
import subprocess
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
MUTANTS = json.loads((HERE / "mutants.json").read_text())
WORK = HERE / "target" / "mutants"


def suite(tree):
    env = dict(os.environ, CARGO_TARGET_DIR=str(WORK / "build"))
    try:
        return subprocess.run(["cargo", "test", "--release", "--offline", "-q"], cwd=tree, env=env,
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False,
                              timeout=600).returncode
    except subprocess.TimeoutExpired:
        return 1


class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_the_tests_kill_it(self):
        root = WORK / "tree"
        tree = root / "benchmarks" / HERE.name
        shutil.rmtree(tree, ignore_errors=True)
        tree.mkdir(parents=True)
        if not (root / "userland").exists():
            (root / "userland").symlink_to(HERE.parent.parent / "userland")
        # Copied with the time of the copy, never the time of the file:
        # cargo rebuilds by time, and the last run built a mutant.
        for name in ("Cargo.toml", "Cargo.lock", "src", "tests"):
            if (HERE / name).is_dir():
                shutil.copytree(HERE / name, tree / name, copy_function=shutil.copyfile)
            else:
                shutil.copyfile(HERE / name, tree / name)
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
