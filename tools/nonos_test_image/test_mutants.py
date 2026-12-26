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

"""Each rule of the test image and its row walk (mutants.json), broken in a copy of
rows.py, walk.py, the stamp, the pinned store sizes or the region of its packs,
must fail the suite; the unmutated copy must pass, and a mutant
that no longer applies exactly once fails too, so none rots into testing
nothing."""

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
COPY = ("tools/nonos_drive/__init__.py", "tools/nonos_drive/batch.py",
        "tools/nonos_test_image/__init__.py", "tools/nonos_test_image/rows.py", "tools/nonos_test_image/walk.py",
        "tools/nonos_test_image/judge.py", "tools/nonos_libc_compare/__init__.py", "tools/nonos_libc_compare/parse.py",
        "tools/nonos_test_image/rows.toml", "tools/nonos_test_image/test_rows.py",
        "tools/nonos_test_image/test_walk.py", "tools/nonos_test_image/test_judge.py", "tools/nonos-drive-rows", "tools/nonos-test-image",
        "tools/nonos_test_image/sizes.py", "tools/nonos_test_image/store-sizes.txt", "tools/nonos_test_image/test_sizes.py",
        "tools/nonos_test_image/test_region.py", "tools/nix/store.json", "tools/nonos_preflight/__init__.py",
        "tools/nonos_preflight/checks.py", "tools/nonos_seal/__init__.py", "tools/nonos_seal/test_region.py",
        "tools/nonos_seal/toolchains.py", "Cargo.toml", "tools/nonos_qemu/__init__.py",
        "tools/nonos_qemu/install_target.py", "tools/nonos_test_image/kept/install.steps",
        "tools/nonos_test_image/kept/first.steps", "tools/nonos_test_image/kept/second.steps")
# Read by the registry test, never mutated.
LINKED = ("userland", "benchmarks", "tools/nonos_boot_lanes", "tools/nonos_need", "tools/nonos_dev_image",
          "tools/nonos_kernel_replay", "tools/nonos_image_twice", "src/memory/heap")
# Folders some files of which are copied: the rest of each is linked.
REST = ("tools/nonos_seal",)


def suite(tree: Path) -> int:
    try:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", "nonos_test_image.test_rows",
                               "nonos_test_image.test_walk", "nonos_test_image.test_judge",
                               "nonos_test_image.test_sizes", "nonos_test_image.test_region"],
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
            for folder in REST:
                for p in (ROOT / folder).iterdir():
                    if not (tree / folder / p.name).exists():
                        (tree / folder / p.name).symlink_to(p, target_is_directory=p.is_dir())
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
