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
"""pack.py against the names the store gives one owner: the libc++
headers of the carried sysroot left out and its archives kept, a folder
that only starts with the same letters kept, and a pack that leaves its
run no room refused before it is written."""

import io
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path
from unittest import mock

from nonos_llvm import pack, pins

ROOT = Path(__file__).resolve().parents[2]
TEST = ROOT / "userland/nonos_llvm/test"
SYS = "nonos/x86_64/usr"
CARRIED = ("bin/x86_64-nonos-user.cfg", "lib/clang/21/include/stddef.h",
           f"{SYS}/include/stdio.h", f"{SYS}/include/c++/v1/vector",
           f"{SYS}/include/c++/v1/__algorithm/copy.h", f"{SYS}/include/c++x/keep.h",
           f"{SYS}/lib/libc++.a", f"{SYS}/lib/libc.a")


def layout(d):
    """A carried layout and the amalgamation, under `d`; (carried, src)."""
    carried, src = Path(d) / "llvm", Path(d) / "src"
    for f in CARRIED:
        (carried / f).parent.mkdir(parents=True, exist_ok=True)
        (carried / f).write_text(f)
    src.mkdir()
    for f in pins.SQLITE_FILES:
        (src / f).write_text(f)
    return carried, src


class Names(unittest.TestCase):
    def test_the_libcxx_headers_stay_out_and_the_archives_stay(self):
        with tempfile.TemporaryDirectory() as d:
            carried, src = layout(d)
            names = [n for n, _ in pack.files(carried, src, TEST)]
            self.assertFalse(any("/include/c++/" in n for n in names), names)
            self.assertIn(f"llvm/{SYS}/include/stdio.h", names)
            self.assertIn(f"llvm/{SYS}/include/c++x/keep.h", names)
            self.assertIn(f"llvm/{SYS}/lib/libc++.a", names)
            self.assertIn("llvm/lib/clang/21/include/stddef.h", names)

    def test_a_pack_over_the_names_is_refused_unwritten(self):
        with tempfile.TemporaryDirectory() as d:
            carried, src = layout(d)
            out = Path(d) / "cc-test.pack"
            argv = [str(out), "--carried", str(carried), "--sources", str(src), "--test", str(TEST)]
            held = pack.names(pack.files(carried, src, TEST)) + pack.RUN_NAMES
            with mock.patch.object(pack, "names_max", return_value=held - 1):
                with self.assertRaises(SystemExit) as e:
                    pack.main(argv)
            self.assertIn(f"{held} names with the run, over {held - 1}", str(e.exception))
            self.assertFalse(out.exists())
            with mock.patch.object(pack, "names_max", return_value=held), redirect_stdout(io.StringIO()):
                self.assertEqual(pack.main(argv), 0)
            self.assertTrue(out.exists())

    def test_the_bound_is_the_one_of_the_store(self):
        self.assertEqual(pack.names_max(pack.ROOT), 2048)


if __name__ == "__main__":
    unittest.main()
