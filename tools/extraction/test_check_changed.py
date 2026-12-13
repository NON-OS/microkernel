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


if __name__ == "__main__":
    unittest.main()
