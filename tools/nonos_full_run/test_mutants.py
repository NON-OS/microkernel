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
"""Each rule of the full run, broken (mutants.json), must fail
test_full_run.py: each mutant is applied in a copy of the tree whose
nonos_full_run is its own and whose other files are the checkout's, the
unmutated copy must pass, and a mutant that no longer applies exactly once
fails too, so none rots into testing nothing."""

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
JOBS = max(1, int(os.environ.get("NONOS_MUTANT_JOBS", min(os.cpu_count() or 1, 4))))
OWN = ("tools/nonos_full_run", "tools/nonos-full-run")


def copy_of(tree):
    """A tree of links to the checkout, but for the run's own files."""
    (tree / "tools").mkdir(parents=True)
    for p in ROOT.iterdir():
        if p.name not in ("tools", ".git", "target"):
            (tree / p.name).symlink_to(p, target_is_directory=p.is_dir())
    for p in (ROOT / "tools").iterdir():
        rel = f"tools/{p.name}"
        if rel in OWN:
            (shutil.copytree if p.is_dir() else shutil.copy2)(p, tree / rel, **(
                {"ignore": shutil.ignore_patterns("__pycache__")} if p.is_dir() else {}))
        else:
            (tree / rel).symlink_to(p, target_is_directory=p.is_dir())
    return tree


def suite(tree):
    try:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", "-f", "nonos_full_run.test_full_run"],
                              cwd=tree / "tools", stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                              env=dict(os.environ, PYTHONDONTWRITEBYTECODE="1"), timeout=600).returncode
    except subprocess.TimeoutExpired:
        return 1


def verdict(m, trees):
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


class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_the_suite_kills_it(self):
        with tempfile.TemporaryDirectory() as d:
            trees, wide = queue.Queue(), JOBS
            for n in range(wide):
                trees.put(copy_of(Path(d, str(n))))
            self.assertEqual(suite(Path(d, "0")), 0, "the unmutated copy fails")
            with ThreadPoolExecutor(wide) as pool:
                got = dict(zip((m["name"] for m in MUTANTS), pool.map(lambda m: verdict(m, trees), MUTANTS)))
            self.assertEqual({n: v for n, v in got.items() if v != "killed"}, {})


if __name__ == "__main__":
    unittest.main()
