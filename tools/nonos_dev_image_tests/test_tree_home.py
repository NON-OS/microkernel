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

"""HW-T1-005: the copy tools/nonos-dev-image builds in sat inside the
checkout, so cargo there read the copy .cargo/config.toml and the
those of checkout, joined their rustflags, and passed every flag twice,
`-Z branch-protection` among them. The copy files now live outside the
checkout, at tree_home(), and target/dev/tree is a link to them. These tests
make a checkout and its copy in a temporary directory, as the tool does, and
ask cargo what rustflags it reads in the copy."""

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

from test_features import load

ROOT = Path(__file__).resolve().parent.parent.parent
CONFIG = ROOT / ".cargo/config.toml"
TOOLCHAIN = ROOT / "rust-toolchain.toml"
FLAG = "branch-protection=bti,pac-ret"


def rustflags(cwd):
    """The rustflags of the aarch64 kernel target as cargo reads them in `cwd`."""
    r = subprocess.run(
        ["cargo", "-Zunstable-options", "config", "get", "target.aarch64-nonos.rustflags"],
        cwd=cwd, capture_output=True, text=True, check=True)
    return r.stdout


class TreeHome(unittest.TestCase):
    def setUp(self):
        self.t = load()
        self.dir = tempfile.TemporaryDirectory()
        base = Path(self.dir.name)
        self.checkout = base / "checkout"
        (self.checkout / ".cargo").mkdir(parents=True)
        shutil.copy2(CONFIG, self.checkout / ".cargo/config.toml")
        shutil.copy2(TOOLCHAIN, self.checkout / "rust-toolchain.toml")
        self.t.paths.ROOT = self.checkout
        self.t.TREE = self.t.paths.TREE = self.checkout / "target/dev/tree"
        self.cache = base / "cache"
        self.env = os.environ.get("XDG_CACHE_HOME")
        os.environ["XDG_CACHE_HOME"] = str(self.cache)

    def tearDown(self):
        if self.env is None:
            os.environ.pop("XDG_CACHE_HOME", None)
        else:
            os.environ["XDG_CACHE_HOME"] = self.env
        self.dir.cleanup()

    def fill(self, tree):
        """The two files of the copy these tests read, as sync() copies them."""
        (tree / ".cargo").mkdir(parents=True, exist_ok=True)
        shutil.copy2(CONFIG, tree / ".cargo/config.toml")
        shutil.copy2(TOOLCHAIN, tree / "rust-toolchain.toml")

    def test_the_copy_lives_outside_the_checkout_behind_its_link(self):
        self.t.place_tree()
        home = self.t.tree_home()
        self.assertTrue(self.t.TREE.is_symlink())
        self.assertEqual(Path(os.readlink(self.t.TREE)), home)
        self.assertFalse(home.resolve().is_relative_to(self.checkout.resolve()))
        self.t.place_tree()
        self.assertEqual(Path(os.readlink(self.t.TREE)), home, "placed again, the same")

    def test_the_seal_still_knows_the_copy_and_finds_the_checkouts_key(self):
        (self.checkout / ".keys").mkdir()
        (self.checkout / self.t.OPERATOR_PUB).write_bytes(b"checkout key")
        self.t.place_tree()
        real = os.path.realpath(self.t.TREE)
        # nonos_seal/dev_market.py: in_dev_tree() and extra() guard.
        self.assertTrue(real.endswith(os.sep + os.path.join("target", "dev", "tree")))
        guard = os.path.join(real, "..", "..", "..", self.t.OPERATOR_PUB)
        with open(guard, "rb") as f:
            self.assertEqual(f.read(), b"checkout key")

    def test_a_copy_made_inside_the_checkout_is_moved_out_whole(self):
        self.t.TREE.mkdir(parents=True)
        (self.t.TREE / "kept").write_text("x\n")
        self.t.place_tree()
        self.assertEqual((self.t.tree_home() / "kept").read_text(), "x\n")
        self.assertEqual((self.t.TREE / "kept").read_text(), "x\n")

    @unittest.skipUnless(shutil.which("cargo"), "cargo is not on PATH")
    def test_cargo_in_the_copy_reads_each_rustflag_once(self):
        self.t.place_tree()
        self.fill(self.t.TREE)
        self.assertEqual(rustflags(self.t.TREE).count(FLAG), 1)

    @unittest.skipUnless(shutil.which("cargo"), "cargo is not on PATH")
    def test_a_copy_inside_the_checkout_read_each_twice(self):
        nested = self.checkout / "target/dev/nested"
        self.fill(nested)
        self.assertEqual(rustflags(nested).count(FLAG), 2, "the finding, reproduced")
