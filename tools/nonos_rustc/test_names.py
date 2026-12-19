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
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from nonos_rustc import pack, procmacro, prune
from nonos_rustc.test_prune import workspace


class PackForNonosTest(unittest.TestCase):
    def pack(self, max_files):
        """pack.main --for-nonos over the workspace, the store of a root
        holding `max_files`; returns the path of the pack."""
        tmp = Path(tempfile.mkdtemp())
        self.addCleanup(subprocess.run, ["rm", "-rf", str(tmp)], check=True)
        workspace(tmp / "crate")
        (tmp / "root" / prune.TYPES).parent.mkdir(parents=True)
        (tmp / "root" / prune.TYPES).write_text(f"pub const MAX_FILES: usize = {max_files};\n")
        meta = procmacro.metadata(tmp / "crate", "x86_64-unknown-linux-gnu")
        test = Path(__file__).resolve().parents[2] / "userland/nonos_rustc/test"
        with mock.patch.object(pack.procmacro, "metadata", return_value=meta), mock.patch("builtins.print"):
            pack.main([str(tmp / "p"), "--crate", str(tmp / "crate"), "--test", str(test),
                       "--for-nonos", str(tmp / "root")])
        return tmp / "p"

    def test_a_pack_with_room_for_the_build_is_written(self):
        self.assertTrue(self.pack(8192).is_file())

    def test_a_pack_that_leaves_the_build_no_room_is_refused(self):
        with self.assertRaises(SystemExit):
            self.pack(4 * prune.BUILD_NAMES)


class NamesTest(unittest.TestCase):
    def test_each_file_and_each_directory_above_it_is_one_name(self):
        self.assertEqual(prune.names([("a/b/c", ""), ("a/b/d", ""), ("a/e", ""), ("f", "")]), 6)

    def test_the_owner_holds_a_quarter_of_the_files_of_the_store(self):
        root = Path(__file__).resolve().parents[2]
        self.assertEqual(prune.names_max(root), 2048)

    def test_a_store_bound_of_another_form_is_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / prune.TYPES).parent.mkdir(parents=True)
            (Path(tmp) / prune.TYPES).write_text("pub const MAX_FILES: usize = 1 << 13;\n")
            with self.assertRaises(SystemExit):
                prune.names_max(tmp)


if __name__ == "__main__":
    unittest.main()
