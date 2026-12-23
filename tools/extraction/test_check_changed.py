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

"""Which changed files a crate mounts. Run with
python3 -m unittest discover -s tools/extraction -p 'test_*.py'."""

import os
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import check_changed as cc  # noqa: E402


class Mounts(unittest.TestCase):
    def crate(self, *paths):
        """A crate under a scratch root that mounts each path from src/."""
        root = Path(tempfile.mkdtemp(prefix="nonos-mounts-"))
        self.addCleanup(shutil.rmtree, root)
        src = root / "crate/src"
        src.mkdir(parents=True)
        (src / "lib.rs").write_text("".join(
            '#[path = "../../%s"]\nmod m%d;\n' % (p, i) for i, p in enumerate(paths)))
        old, cc.ROOT = cc.ROOT, root
        self.addCleanup(setattr, cc, "ROOT", old)
        return cc.mounts(root / "crate")

    def test_a_file_mount_takes_that_file_alone(self):
        ms = self.crate("src/a/b.rs")
        self.assertEqual(ms, {"src/a/b.rs"})
        self.assertTrue(cc.reaches(ms, "src/a/b.rs"))
        self.assertFalse(cc.reaches(ms, "src/a/c.rs"))

    def test_a_mod_rs_mount_takes_its_directory(self):
        ms = self.crate("src/a/mod.rs")
        self.assertTrue(cc.reaches(ms, "src/a/deep/c.rs"))
        self.assertFalse(cc.reaches(ms, "src/ab/c.rs"))

    def test_a_directory_mount_takes_the_files_under_it(self):
        for written in ("src/syscall", "src/syscall/"):
            ms = self.crate(written)
            self.assertEqual(ms, {"src/syscall/"})
            self.assertTrue(cc.reaches(ms, "src/syscall/numbers/defs.rs"))
            self.assertTrue(cc.reaches(ms, "src/syscall/contract/cap_table/mk_proc.rs"))
            self.assertFalse(cc.reaches(ms, "src/syscalls/x.rs"))
            self.assertFalse(cc.reaches(ms, "src/memory/a.rs"))

    def test_the_cap_table_crate_mounts_the_syscall_tree(self):
        ms = cc.mounts(cc.ROOT / "verification/extraction/sweep/cap_table")
        self.assertTrue(cc.reaches(ms, "src/syscall/numbers/defs.rs"))
        self.assertTrue(cc.reaches(ms, "src/syscall/caps/checks/memory.rs"))

    def test_a_mounted_file_takes_what_it_includes(self):
        d = "verification/extraction/module/syscall_dispatch_router_microkernel_ops_ops1"
        ms = cc.mounts(cc.ROOT / d)
        for f in ("defs.rs", "defs_more.rs", "defs_last.rs"):
            self.assertTrue(cc.reaches(ms, "src/syscall/numbers/" + f), f)


class FixedPoint(unittest.TestCase):
    """mount_walk on a fixture tree: include! and #[path] followed to the end."""

    def tree(self, files):
        root = Path(tempfile.mkdtemp(prefix="nonos-walk-"))
        self.addCleanup(shutil.rmtree, root)
        for rel, text in files.items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(text)
        return root, cc.mount_walk.mounts(root / "crate", root)

    def test_an_include_chain_is_followed_to_its_end(self):
        root, ms = self.tree({
            "crate/src/lib.rs": '#[path = "../../src/a.rs"]\nmod a;\n',
            "src/a.rs": 'include!("b/b.rs");\n',
            "src/b/b.rs": 'include!( "../c.rs" );\n',
            "src/c.rs": 'include!("a.rs");\n',
            "src/d.rs": "",
        })
        for f in ("src/a.rs", "src/b/b.rs", "src/c.rs"):
            self.assertTrue(cc.reaches(ms, f), f)
        self.assertFalse(cc.reaches(ms, "src/d.rs"), "a cycle ends, nothing else taken")

    def test_a_path_inside_a_mounted_directory_is_followed(self):
        root, ms = self.tree({
            "crate/src/lib.rs": '#[path = "../../src/dir"]\nmod dir;\n',
            "src/dir/mod.rs": "mod inner;\n",
            "src/dir/inner.rs": '#[path = "../far/x.rs"]\nmod x;\n',
            "src/far/x.rs": 'include!("y.rs");\n',
            "src/far/y.rs": "",
            "src/far/z.rs": "",
        })
        self.assertTrue(cc.reaches(ms, "src/dir/inner.rs"))
        self.assertTrue(cc.reaches(ms, "src/far/x.rs") and cc.reaches(ms, "src/far/y.rs"))
        self.assertFalse(cc.reaches(ms, "src/far/z.rs"))

    def test_a_mounted_mod_rs_takes_what_its_directory_includes(self):
        root, ms = self.tree({
            "crate/src/lib.rs": '#[path = "../../src/m/mod.rs"]\nmod m;\n',
            "src/m/mod.rs": "mod deep;\n",
            "src/m/deep.rs": 'include!("../n/n.rs");\n',
            "src/n/n.rs": "",
        })
        self.assertTrue(cc.reaches(ms, "src/n/n.rs"))

    def test_the_mounts_of_a_crate_are_walked_once_for_all_files(self):
        with mock.patch.object(cc, "mounts", return_value={"src/a.rs"}) as walk:
            self.assertTrue(cc.reaches_any("crate", ["src/x.rs", "src/y.rs", "src/a.rs"]))
            self.assertFalse(cc.reaches_any("crate", ["src/x.rs", "src/y.rs"]))
            self.assertEqual(walk.call_count, 2)
            self.assertFalse(cc.reaches_any("crate", []))
            self.assertEqual(walk.call_count, 2)


if __name__ == "__main__":
    unittest.main()
