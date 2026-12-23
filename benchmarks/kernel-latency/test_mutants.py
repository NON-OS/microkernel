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
"""Each rule of the run's readers, broken (mutants.json), must fail their
tests: the failure list, the boot gap reader and the ELF reader of the
initramfs writer. Each mutant is applied to a copy of them whose unmutated
form must pass, and a mutant that no longer applies exactly once fails
too, so none rots into testing nothing.

    python3 -m unittest benchmarks/kernel-latency/test_mutants.py"""

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
MUTANTS = json.loads((HERE / "mutants.json").read_text())
FILES = ("failures.py", "bootlog.py", "initramfs.py")
TESTS = ("test_failures", "test_bootlog", "test_initramfs", "test_elf_inputs")


def suite(tree):
    try:
        return subprocess.run([sys.executable, "-m", "unittest", *TESTS], cwd=tree, stdout=subprocess.DEVNULL,
                              stderr=subprocess.DEVNULL, check=False, timeout=120).returncode
    except subprocess.TimeoutExpired:
        return 1


class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_the_tests_kill_it(self):
        with tempfile.TemporaryDirectory() as d:
            tree = Path(d)
            for name in FILES + tuple(t + ".py" for t in TESTS):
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
