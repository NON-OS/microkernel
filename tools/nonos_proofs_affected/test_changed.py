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
"""A file deleted while a near copy of it is added elsewhere is two changes: the
crate that lost it and the crate that gained it are both picked. Git calls
such a pair a rename, and names the new path alone."""

import subprocess
import tempfile
import unittest
from pathlib import Path

from . import affected

CARD = "".join(f"pub const R{i}: u32 = {i};\n" for i in range(40))
MOUNT = '#[path = "../../../kern/card.rs"]\nmod card;\n'
FOLDER = '#[path = "../../../kern/card/mod.rs"]\nmod card;\n'
NAMES = ('fn root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../..") }\n'
         'const CARD: &str = "kern/card.rs";\n')


def git(root, *args):
    subprocess.run(["git", "-C", str(root), "-c", "user.name=t", "-c", "user.email=t", "-c",
                    "commit.gpgsign=false", *args], check=True, capture_output=True)


def put(root, files):
    for path, text in files.items():
        (root / path).parent.mkdir(parents=True, exist_ok=True)
        (root / path).write_text(text)


class Moved(unittest.TestCase):
    def picked(self, old, lib):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d).resolve()
            put(root, {old: CARD, "u/a_proofs/Cargo.toml": "[package]\n", "u/a_proofs/src/lib.rs": lib,
                       "u/b_proofs/Cargo.toml": "[package]\n", "u/b_proofs/src/lib.rs": ""})
            git(root, "init", "-q", "-b", "main")
            git(root, "config", "diff.renames", "true")
            git(root, "add", "-A")
            git(root, "commit", "-q", "-m", "base")
            git(root, "checkout", "-q", "-b", "unit")
            (root / old).unlink()
            put(root, {"u/b_proofs/src/card.rs": CARD + "pub const LAST: u32 = 40;\n"})
            git(root, "add", "-A")
            git(root, "commit", "-q", "-m", "unit")
            return sorted(c.dir.name for c in affected.reached(root, affected.changed(root, "main")))

    def test_the_crate_that_lost_a_file_is_picked_with_the_one_that_gained_it(self):
        self.assertEqual(self.picked("u/a_proofs/src/card.rs", "mod card;\n"), ["a_proofs", "b_proofs"])

    def test_a_crate_that_mounts_what_is_gone_is_picked(self):
        self.assertEqual(self.picked("kern/card.rs", MOUNT), ["a_proofs", "b_proofs"])
        self.assertEqual(self.picked("kern/card/mod.rs", FOLDER), ["a_proofs", "b_proofs"])
        self.assertEqual(self.picked("kern/card/deep/part.rs", FOLDER), ["a_proofs", "b_proofs"])

    def test_a_crate_whose_test_names_what_is_gone_is_picked(self):
        self.assertEqual(self.picked("kern/card.rs", NAMES), ["a_proofs", "b_proofs"])
        self.assertEqual(self.picked("kern/other.rs", NAMES), ["b_proofs"])


if __name__ == "__main__":
    unittest.main()
