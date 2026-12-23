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
"""Each rule of the soak verdict, broken (mutants.json), must fail the
tests of this directory. Each mutant is applied to a copy of its Python
files and steps, beside the launcher table and the test rows they read,
whose unmutated form must pass, and a mutant that no longer applies
exactly once fails too, so none rots into testing nothing.

    python3 -m unittest benchmarks/soak/test_mutants.py"""

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
MUTANTS = json.loads((HERE / "mutants.json").read_text())
TESTS = ("test_soak", "test_load", "test_checkpoint", "test_judge")


def suite(tree):
    try:
        return subprocess.run([sys.executable, "-m", "unittest", *TESTS], cwd=tree, stdout=subprocess.DEVNULL,
                              stderr=subprocess.DEVNULL, check=False, timeout=120).returncode
    except subprocess.TimeoutExpired:
        return 1


class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_the_tests_kill_it(self):
        with tempfile.TemporaryDirectory() as d:
            tree = Path(d) / "benchmarks" / HERE.name
            tree.mkdir(parents=True)
            for name in ("userland", "tools"):
                (Path(d) / name).symlink_to(HERE.parent.parent / name)
            # The rows name steps files of other benchmarks too.
            for other in HERE.parent.iterdir():
                if other.is_dir() and other.name != HERE.name:
                    (Path(d) / "benchmarks" / other.name).symlink_to(other)
            for path in [*HERE.glob("*.py"), *HERE.glob("*.steps")]:
                if path.name != Path(__file__).name:
                    shutil.copyfile(path, tree / path.name)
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
