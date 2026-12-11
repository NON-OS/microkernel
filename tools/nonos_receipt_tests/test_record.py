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

"""Two builds of one commit wrote receipts that differed in their verdict
alone: each held itself to the receipt on disk, which the build before had
just rewritten. nonos-receipt now holds a build to the receipt the commit
holds, so the second build writes the bytes the first wrote."""

import importlib.machinery
import importlib.util
import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = os.path.join(os.path.dirname(HERE), "nonos-receipt")
GIT = ["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"]


def load():
    loader = importlib.machinery.SourceFileLoader("nonos_receipt", TOOL)
    spec = importlib.util.spec_from_loader("nonos_receipt", loader)
    mod = importlib.util.module_from_spec(spec)
    loader.exec_module(mod)
    return mod


def receipt(commit, kernel):
    return {"name": "dev", "commit": commit, "inputs": {"a": "1"}, "toolchain": "t",
            "artifacts": {"kernel": kernel, "loader": "bb"}}


class Record(unittest.TestCase):
    def setUp(self):
        self.mod = load()
        self.root = Path(tempfile.mkdtemp())
        self.receipts = self.root / "receipts"
        subprocess.run([*GIT, "init", "-q", str(self.root)], check=True)

    def commit(self, r):
        self.receipts.mkdir(exist_ok=True)
        (self.receipts / "dev.json").write_text(json.dumps(r))
        subprocess.run([*GIT, "-C", str(self.root), "add", "-A"], check=True)
        subprocess.run([*GIT, "-C", str(self.root), "commit", "-qm", "r"], check=True)

    def build(self, kernel="aa"):
        self.mod.record(receipt("c1", kernel), self.receipts, self.root)
        return (self.receipts / "dev.json").read_bytes()

    def test_two_builds_of_one_commit_write_the_same_bytes(self):
        self.commit(receipt("c0", "00"))
        first, second = self.build(), self.build()
        self.assertEqual(first, second)
        self.assertIn(b"CHANGED: 1 of 2", first)

    def test_the_build_is_held_to_the_committed_receipt_not_the_file(self):
        self.commit(receipt("c1", "aa"))
        (self.receipts / "dev.json").write_text(json.dumps(receipt("c1", "zz")))
        self.assertIn(b"REPRODUCED: all 2", self.build())

    def test_a_tree_with_no_committed_receipt_is_a_first_receipt(self):
        self.receipts.mkdir()
        (self.receipts / "core.json").write_text("{}")
        subprocess.run([*GIT, "-C", str(self.root), "add", "-A"], check=True)
        subprocess.run([*GIT, "-C", str(self.root), "commit", "-qm", "r"], check=True)
        for _ in range(2):
            self.assertIn(b"first receipt for this profile", self.build())

    def test_outside_a_repository_the_file_on_disk_is_the_base(self):
        root = Path(tempfile.mkdtemp())
        (root / "receipts").mkdir()
        (root / "receipts" / "dev.json").write_text(json.dumps(receipt("c1", "aa")))
        verdict, _ = self.mod.record(receipt("c1", "aa"), root / "receipts", root)
        self.assertTrue(verdict.startswith("REPRODUCED"), verdict)


if __name__ == "__main__":
    unittest.main()
