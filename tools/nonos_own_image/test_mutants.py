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

"""Each rule of the guard reader, the check, the proof and the ceiling (mutants.json),
broken in a copy of the tool or its make rule, must fail the suite; the
unmutated copy must pass, and a mutant that no longer applies exactly once
fails too, so none rots into testing nothing."""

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
COPY = ("tools/nonos_own_image/__init__.py", "tools/nonos_own_image/guards.py",
        "tools/nonos_own_image/cargo.py", "tools/nonos_own_image/test_cargo.py",
        "tools/nonos_own_image/ceiling.py", "tools/nonos_own_image/test_ceiling.py",
        "tools/nonos_own_image/started.py", "tools/nonos_own_image/test_started.py",
        "tools/nonos_own_image/test_guards.py", "tools/nonos_own_image/test_own.py",
        "tools/nonos-own-image", "tools/nix/profiles.json", "tools/nix/capsules.json",
        "mk/20-build.mk", "build_trust_stage.rs", "Cargo.toml")
# Read by the suite, never mutated.
LINKED = ("src", "userland")


def suite(tree: Path) -> int:
    try:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", "nonos_own_image.test_guards",
                               "nonos_own_image.test_own", "nonos_own_image.test_cargo",
                               "nonos_own_image.test_ceiling", "nonos_own_image.test_started"],
                              cwd=tree / "tools", stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                              check=False, timeout=300).returncode
    except subprocess.TimeoutExpired:
        return 1


class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_the_suite_kills_it(self):
        with tempfile.TemporaryDirectory() as d:
            tree = Path(d)
            for rel in COPY:
                (tree / rel).parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(ROOT / rel, tree / rel)
            for rel in LINKED:
                (tree / rel).parent.mkdir(parents=True, exist_ok=True)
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
