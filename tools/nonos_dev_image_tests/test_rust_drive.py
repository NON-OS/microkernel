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
"""--rust-drive commands: the packer built in the copy, then the sysroot
packed and signed with the throwaway anchor of the copy, and nothing read from
the keys of the checkout."""

import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

import nonos_dev_drive  # noqa: E402


class RustDrive(unittest.TestCase):
    def test_the_drive_is_packed_and_signed_with_the_copys_keys(self):
        with tempfile.TemporaryDirectory() as d:
            tree = Path(d) / "target/dev/tree"
            build, pack = nonos_dev_drive.commands(tree, "/sysroot", "rust nightly-2026-01-16")
            self.assertEqual(build[:3], ["cargo", "build", "--release"])
            self.assertEqual(pack[1:3], ["/sysroot", str(tree.resolve() / "target/dev/pkg-rust.img")])
            keys = [pack[i + 1] for i, w in enumerate(pack) if w.startswith("--sign-")]
            self.assertEqual(len(keys), 2)
            for k in keys:
                self.assertTrue(k.startswith(str(tree.resolve() / ".keys")), k)
            self.assertIn("--serial", pack)

    def test_a_key_outside_the_copy_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            tree = Path(d) / "tree"
            (tree / ".keys").mkdir(parents=True)
            (tree / ".keys/nonos_trust_anchor_ed25519.seed").symlink_to(Path(d) / "real.seed")
            with self.assertRaisesRegex(SystemExit, "outside the copy"):
                nonos_dev_drive.commands(tree, "/sysroot", "rust")


if __name__ == "__main__":
    unittest.main()
