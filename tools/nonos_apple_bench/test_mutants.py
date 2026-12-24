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

"""Each rule of the bench, broken (mutants.json), must fail one of its
suites: every mutant is applied to a copy of the package, whose unmutated
copy must pass, and a mutant that no longer applies exactly once fails too,
so none rots into testing nothing."""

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
SUITES = ("test_patch", "test_build", "test_panel", "test_guest")
# What the package reads of the tree beside itself.
BESIDE = ("scripts", "tools/nonos_selftest", "src/sys/boot_log/font")


def suites(mutant=None):
    """The exit code of the suites on a copy with `mutant` applied, or None
    when it does not apply exactly once."""
    with tempfile.TemporaryDirectory(prefix="nab-") as d:
        package = Path(d) / "tools" / HERE.name
        shutil.copytree(HERE, package, ignore=shutil.ignore_patterns("__pycache__"))
        for path in BESIDE:
            (Path(d) / path).parent.mkdir(parents=True, exist_ok=True)
            (Path(d) / path).symlink_to(ROOT / path)
        if mutant:
            path = package / mutant["file"]
            text = path.read_text()
            if text.count(mutant["old"]) != 1:
                return None
            path.write_text(text.replace(mutant["old"], mutant["new"]))
        return subprocess.run([sys.executable, "-B", "-m", "unittest", "-f", *(f"{HERE.name}.{s}" for s in SUITES)],
                              cwd=package.parent, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                              check=False, timeout=300).returncode


class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_a_suite_kills_it(self):
        self.assertEqual(suites(), 0, "the unmutated copy fails")
        mutants = json.loads((HERE / "mutants.json").read_text())
        with ThreadPoolExecutor(os.cpu_count()) as pool:
            codes = dict(zip((m["name"] for m in mutants), pool.map(suites, mutants)))
        self.assertEqual(len(codes), len(mutants), "two mutants share a name")
        self.assertEqual({n: c for n, c in codes.items() if not c}, {}, "None no longer applies once, 0 survives")


if __name__ == "__main__":
    unittest.main()
