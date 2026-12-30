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
rows.py, walk.py, printed.py, the stamp, the pinned store sizes or the region of its packs,
must fail the suite; the unmutated copy must pass, and a mutant
that no longer applies exactly once fails too, so none rots into testing
nothing. The mutants run side by side, each worker in a copy of its own
(NONOS_MUTANT_JOBS, else one per processor)."""

import json
import os
import queue
import shutil
import subprocess
import sys
import tempfile
import threading
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
MUTANTS = json.loads((HERE / "mutants.json").read_text())
COPY = ("tools/nonos_drive/__init__.py", "tools/nonos_drive/batch.py",
        "tools/nonos_test_image/__init__.py", "tools/nonos_test_image/models.py", "tools/nonos_test_image/rows.py", "tools/nonos_test_image/walk.py",
        "tools/nonos_test_image/judge.py", "tools/nonos_test_image/printed.py", "tools/nonos_test_image/share.py",
        "tools/nonos_test_image/seen.py", "tools/nonos_test_image/seen.toml", "tools/nonos_test_image/test_seen.py",
        ".github/workflows/ci-test-rows.yml", "tools/nonos_test_image/test_share.py", "tools/nonos_test_image/test_printed.py",
        "tools/nonos_libc_compare/__init__.py", "tools/nonos_libc_compare/parse.py",
        "tools/nonos_test_image/rows.toml", "tools/nonos_test_image/test_rows.py",
        "tools/nonos_test_image/test_walk.py", "tools/nonos_test_image/test_judge.py", "tools/nonos-drive-rows", "tools/nonos-test-image",
        "tools/nonos_test_image/sizes.py", "tools/nonos_test_image/store-sizes.txt", "tools/nonos_test_image/test_sizes.py",
        "tools/nonos_test_image/early.py", "tools/nonos_test_image/pairs.py", "tools/nonos_test_image/pairs.toml",
        "tools/nonos_test_image/test_region.py", "tools/nix/store.json", "tools/nix/image.nix", "tools/nix/capsules.json", "tools/nonos_preflight/__init__.py",
        "tools/nonos_preflight/checks.py", "tools/nonos_seal/__init__.py", "tools/nonos_seal/test_region.py",
        "tools/nonos_seal/toolchains.py", "Cargo.toml", "tools/nonos_qemu/__init__.py",
        "tools/nonos_qemu/install_target.py", "tools/nonos_qemu/pkg_drive.py", "tools/nonos_test_image/kept/install.steps",
        "tools/nonos_test_image/kept/first.steps", "tools/nonos_test_image/kept/second.steps",
        "tools/nonos_test_image/lacking.py", "tools/nonos_test_image/test_lacking.py",
        "tools/nonos_test_image/models.py", "tools/nonos_test_image/test_models.py", "tools/nonos-drive-pairs",
        "tools/nonos_test_image/kept/first-hour.steps", "tools/nonos_mirror_folder/drift.py",
        "tools/nonos_dev_image/medium_debs.py")
# Read by the registry test, never mutated.
LINKED = ("userland", "benchmarks", "tools/nonos_boot_lanes", "tools/nonos_need", "tools/nonos_market_catalogue",
          "tools/nonos_linux_pack", "nonos-data",
          "tools/nonos_kernel_replay", "tools/nonos_image_twice", "tools/nonos_qwen_tier", "tools/nonos_tide_ladder", "abi", "src/memory/heap",
          "nonos-bootloader/src/loader/room")
# Folders some files of which are copied: the rest of each is linked.
REST = ("tools/nonos_seal", "tools/nonos_mirror_folder", "tools/nonos_dev_image", "tools/nonos_drive")
JOBS = max(1, int(os.environ.get("NONOS_MUTANT_JOBS", os.cpu_count() or 1)))


def suite(tree: Path) -> int:
    try:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", "nonos_test_image.test_rows",
                               "nonos_test_image.test_walk", "nonos_test_image.test_judge", "nonos_test_image.test_share", "nonos_test_image.test_seen",
                               "nonos_test_image.test_sizes", "nonos_test_image.test_region",
                               "nonos_test_image.test_printed.Units", "nonos_test_image.test_lacking",
                               "nonos_test_image.test_models"],
                              cwd=tree / "tools", stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                              check=False, timeout=300).returncode
    except subprocess.TimeoutExpired:
        return 1


def copy_tree(tree: Path) -> Path:
    """A copy of what the suite reads, at `tree`."""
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
    return tree


def run_mutants(tree: Path, todo: "queue.Queue", stale: list, survivors: list) -> None:
    """Take mutants from `todo` until none are left, each applied to `tree`,
    the suite run, and the file put back."""
    while True:
        try:
            m = todo.get_nowait()
        except queue.Empty:
            return
        path = tree / m["file"]
        text = path.read_text()
        if text.count(m["old"]) != 1:
            stale.append(m["name"])
            continue
        path.write_text(text.replace(m["old"], m["new"]))
        if suite(tree) == 0:
            survivors.append(m["name"])
        path.write_text(text)


class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_the_suite_kills_it(self):
        with tempfile.TemporaryDirectory() as d:
            trees = [copy_tree(Path(d) / str(i)) for i in range(min(JOBS, len(MUTANTS)))]
            self.assertEqual(suite(trees[0]), 0, "the unmutated copy fails")
            todo: queue.Queue = queue.Queue()
            for m in MUTANTS:
                todo.put(m)
            stale, survivors = [], []
            workers = [threading.Thread(target=run_mutants, args=(t, todo, stale, survivors)) for t in trees]
            for w in workers:
                w.start()
            for w in workers:
                w.join()
            self.assertEqual((sorted(stale), sorted(survivors)), ([], []), "(no longer apply once, survive)")

if __name__ == "__main__":
    unittest.main()
