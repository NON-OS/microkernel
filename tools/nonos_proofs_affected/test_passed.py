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
"""passed.py on a small repository: what changes the key of a pass, what
leaves it, and which crates have none."""

import json
import os
import subprocess
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

from . import inputs as inputs_module
from .passed import LASTS, Passes

ENTRY = {"include": ["u/a_proofs", "lib"], "exclude": ["lib/other"], "md": ["doc/a.md"],
         "signed": ["trust/seal.bin"]}
TREE = {
    "tools/nix/inputs.json": json.dumps({"u/a_proofs": ENTRY}),
    "tools/nonos_proofs_affected/run.py": "",
    "Cargo.toml": "",
    "u/a_proofs/lib.rs": "",
    "u/b_proofs/lib.rs": "",
    "lib/one.rs": "",
    "lib/other/two.rs": "",
    "doc/a.md": "",
    "doc/b.md": "",
}


class Key(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name).resolve() / "tree"
        self.store = Path(self.tmp.name).resolve() / "passed"
        for path, text in TREE.items():
            self.write(path, text)
        self.git("init", "-q")
        self.commit()
        self.rustc = mock.patch.object(Passes, "_rustc", return_value="rustc 1")
        self.rustc.start()

    def tearDown(self):
        self.rustc.stop()
        self.tmp.cleanup()

    def git(self, *args):
        subprocess.run(["git", "-C", str(self.root), "-c", "user.name=t", "-c", "user.email=t",
                        "-c", "commit.gpgsign=false", *args], check=True, capture_output=True)

    def write(self, path, text):
        (self.root / path).parent.mkdir(parents=True, exist_ok=True)
        (self.root / path).write_text(text)

    def commit(self):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", "t")

    def key(self, name="u/a_proofs", env=None, never=()):
        return Passes(self.root, self.store, env or {}, never).key(self.root / name)

    def test_a_lane_of_the_crate_with_a_feature_passes_apart(self):
        from .discover import Lane
        plain = self.key()
        lane = Lane("u/a_proofs+f", self.root / "u/a_proofs", ("--features", "f"))
        featured = Passes(self.root, self.store, {}).key(lane)
        self.assertIsNotNone(featured)
        self.assertNotEqual(featured, plain)
        other = Lane("u/a_proofs+g", self.root / "u/a_proofs", ("--features", "g"))
        self.assertNotEqual(Passes(self.root, self.store, {}).key(other), featured)
        self.assertEqual(Passes(self.root, self.store, {}).key(Lane("u/a_proofs", self.root / "u/a_proofs", ())),
                         plain, "the lane of the crate alone is the crate")

    def test_each_input_changes_the_key(self):
        for path in ("u/a_proofs/lib.rs", "lib/one.rs", "doc/a.md", "Cargo.toml",
                     "tools/nonos_proofs_affected/run.py"):
            was = self.key()
            self.write(path, "changed")
            self.commit()
            self.assertNotEqual(self.key(), was, path)

    def test_a_new_file_under_an_input_changes_the_key(self):
        was = self.key()
        self.write("lib/new.rs", "")
        self.commit()
        self.assertNotEqual(self.key(), was)

    def test_what_the_crate_never_reads_leaves_the_key(self):
        was = self.key()
        for path in ("u/b_proofs/lib.rs", "lib/other/two.rs", "doc/b.md"):
            self.write(path, "changed")
        self.commit()
        self.assertEqual(self.key(), was)

    def test_a_page_and_a_nested_crate_below_an_input_leave_the_key(self):
        was = self.key()
        for path in ("u/a_proofs/NOTES.md", "lib/other/README.md"):
            self.write(path, "new")
        self.commit()
        self.assertEqual(self.key(), was)

    def test_the_compiler_the_flags_and_a_signed_file_change_it(self):
        was = self.key()
        with mock.patch.object(Passes, "_rustc", return_value="rustc 2"):
            self.assertNotEqual(self.key(), was)
        self.assertNotEqual(self.key(env={"RUSTFLAGS": "-C opt-level=3"}), was)
        self.assertEqual(self.key(env={"HOME": "x"}), was)
        self.write(".git/info/exclude", "trust\n")
        self.write("trust/seal.bin", "sealed")
        self.assertNotEqual(self.key(), was)

    def test_no_key_for_a_dirty_tree_a_tpm_crate_or_an_unlisted_one(self):
        self.assertIsNone(self.key("u/b_proofs"))
        self.assertIsNone(self.key(never=[self.root / "u/a_proofs"]))
        self.write("doc/b.md", "not committed")
        self.assertIsNone(self.key())

    def test_a_file_only_the_scan_finds_changes_the_key(self):
        self.write("u/a_proofs/lib.rs", '#[path = "../../late/m.rs"]\nmod m;\n')
        self.write("late/m.rs", "")
        self.commit()
        was = self.key()
        self.write("late/m.rs", "changed")
        self.commit()
        inputs_module._edges.cache_clear()
        self.assertNotEqual(self.key(), was)

    def test_a_tree_that_moved_during_the_run_keeps_no_pass(self):
        passes, key = Passes(self.root, self.store, {}), self.key()
        self.write("lib/one.rs", "changed")
        passes.keep(key)
        self.commit()
        passes.keep(key)
        self.assertIsNone(passes.held(key))

    def test_a_pass_holds_for_a_day(self):
        passes, key = Passes(self.root, self.store, {}), self.key()
        self.assertIsNone(passes.held(key))
        passes.keep(key)
        self.assertIsNotNone(passes.held(key))
        old = time.time() - LASTS - 1
        os.utime(self.store / key, (old, old))
        self.assertIsNone(passes.held(key))


if __name__ == "__main__":
    unittest.main()
