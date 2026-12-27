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
"""Every rule here has a mutant in mutants.json, one exact substitution that
removes it. Each is applied to a copy of the tree and the suite must fail;
the unmutated copy must pass; a mutant that no longer applies exactly once
fails too, so none rots into testing nothing. Run:
python3 -m unittest discover -s tools/nonos_market_catalogue -t tools"""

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
MARKET, VFS = "userland/capsule_market/", "userland/capsule_vfs/src/store/fdtable/types.rs"
COPY = ("tools/nonos_market_catalogue", "tools/nonos_linux_pack", "tools/nix/store.json",
        *(MARKET + f for f in ("linux-catalogue.json", "linux-guests.json", "linux-tools.json", "linux-images.json")),
        "userland/capsule_linux/keys/alpine", "userland/capsule_linux/src/linux/install",
        "nonos-data/market/catalogue", "nonos-data/market/images", "nonos-data/market/logos", "userland/capsule_market/logos",
        "userland/capsule_market/src/logos/table.rs", "userland/capsule_linux/src/linux/program_max.rs",
        "userland/capsule_market/linux-catalogue.lock.json", MARKET + "linux-catalogue.sources.lock.json",
        "docs/market/logos-licences.md", "nonos-data/market/index.json", "tools/devnet/market/index.json", VFS,
        "userland/capsule_linux/src/linux/net/routed/endpoint.rs", "userland/capsule_simplex_ui/src/proto/cmd.rs",
        "tools/nonos-source-asset")
MUTANTS = json.loads((HERE / "mutants.json").read_text())
# Mutants run this many at a time, each worker in a tree of its own.
JOBS = max(1, int(os.environ.get("NONOS_MUTANT_JOBS", os.cpu_count() or 1)))


def suite(tree: Path) -> int:
    """The exit status of the suite in `tree`, this test left out; a hang fails."""
    try:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", "discover", "-s",
                               "tools/nonos_market_catalogue", "-t", "tools"], cwd=tree,
                              env=dict(os.environ, NONOS_IN_MUTANT="1"),
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=False, timeout=120).returncode
    except subprocess.TimeoutExpired:
        return 1


@unittest.skipIf(os.environ.get("NONOS_IN_MUTANT"), "inside a mutant run")
class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_the_suite_kills_it(self):
        with tempfile.TemporaryDirectory() as d:
            trees = [copy_tree(Path(d) / str(i)) for i in range(JOBS)]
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
            self.assertEqual((sorted(stale), sorted(survivors)), ([], []),
                             "(no longer apply once, survive the suite)")


def copy_tree(tree: Path) -> Path:
    """A copy of what the suite reads, at `tree`."""
    for rel in COPY:
        (tree / rel).parent.mkdir(parents=True, exist_ok=True)
        (shutil.copytree if (ROOT / rel).is_dir() else shutil.copyfile)(ROOT / rel, tree / rel)
    return tree


def run_mutants(tree: Path, todo: "queue.Queue", stale: list, survivors: list) -> None:
    """Take mutants from `todo` until none are left, each applied to `tree`,
    the suite run, and the file put back."""
    while True:
        try:
            m = todo.get_nowait()
        except queue.Empty:
            return
        path = tree / "tools/nonos_market_catalogue" / m["file"]
        text = path.read_text()
        if text.count(m["old"]) != 1:
            stale.append(m["name"])
            continue
        path.write_text(text.replace(m["old"], m["new"]))
        if suite(tree) == 0:
            survivors.append(m["name"])
        path.write_text(text)

if __name__ == "__main__":
    unittest.main()
