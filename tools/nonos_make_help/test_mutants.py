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
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
MUTANTS = json.loads((HERE / "mutants.json").read_text())
FILES = ("Makefile", "mk/top/dev.mk", "mk/top/boot.mk", "mk/top/config.mk", "mk/top/host.mk", "mk/55-dark-features.mk",
         "mk/56-nsh-release.mk", "tools/nonos-make-help", "tools/nonos-python", "tools/nonos-need",
         "tools/nonos-own-image", "tools/nonos-config", "tools/nix/config.nix", "Cargo.toml")
SUITES = ("nonos_make_help.test_targets", "nonos_make_help.test_host")
TREES = ("tools/nonos_need", "tools/nonos_config", "tools/nonos_make_help", "tools/nonos_own_image")
# Read by the checks of make image, never mutated.
LINKED = ("src", "userland")


def suite(tree: Path) -> int:
    try:
        return subprocess.run([sys.executable, "-m", "unittest", "-f", *SUITES],
                              cwd=tree / "tools", stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                              check=False, timeout=300).returncode
    except subprocess.TimeoutExpired:
        return 1


@unittest.skipUnless(shutil.which("make"), "the targets are read by make")
class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_the_targets_suite_kills_it(self):
        with tempfile.TemporaryDirectory() as d:
            tree = Path(d)
            for rel in FILES:
                (tree / rel).parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(ROOT / rel, tree / rel)
            for rel in TREES:
                shutil.copytree(ROOT / rel, tree / rel, ignore=shutil.ignore_patterns("__pycache__"))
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
