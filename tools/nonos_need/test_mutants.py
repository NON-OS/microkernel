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

"""Each rule of nonos_need, broken (mutants.json), must fail test_need.py:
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
ROOT = HERE.parents[1]
MUTANTS = json.loads((HERE / "mutants.json").read_text())


def suite(tree: Path) -> int:
    try:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", "nonos_need.test_need", "nonos_need.test_install"],
                              cwd=tree / "tools", stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                              check=False, timeout=120).returncode
    except subprocess.TimeoutExpired:
        return 1


class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_the_suite_kills_it(self):
        with tempfile.TemporaryDirectory() as d:
            tree = Path(d)
            shutil.copytree(HERE, tree / "tools/nonos_need", ignore=shutil.ignore_patterns("__pycache__"))
            # gather() asks the disassembler of make inspect whether llvm-objdump
            # is there, the Qwen tier which files the stick still wants, and
            # the stick of make full what its language images take.
            for name in ("nonos_inspect", "nonos_qwen_tier", "nonos_dev_image", "nonos_mirror_folder"):
                shutil.copytree(ROOT / "tools" / name, tree / "tools" / name,
                                ignore=shutil.ignore_patterns("__pycache__"))
            shutil.copyfile(ROOT / "tools/nonos-need", tree / "tools/nonos-need")
            # Where the pins of the Qwen tier are read, never mutated.
            (tree / "userland").symlink_to(ROOT / "userland", target_is_directory=True)
            # Where the pins of the language images are read, never mutated.
            (tree / "nonos-data").symlink_to(ROOT / "nonos-data", target_is_directory=True)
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
