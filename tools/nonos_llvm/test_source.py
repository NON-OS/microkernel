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
"""source.py and pack.py: the members of the LLVM tarball the build reads
and no others, a member that leaves the tree refused; the amalgamation
taken by name from the zip, a zip missing a file refused; and the pack of
cc-test in its names and its order, with what testfixture links."""

import io
import tarfile
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

from nonos_llvm import pack, pins, source

ROOT = Path(__file__).resolve().parents[2]
TOP = pins.LLVM_NAME


def tarball(path, members):
    with tarfile.open(path, "w:xz") as t:
        for name, data in members:
            info = tarfile.TarInfo(name)
            info.size = len(data)
            t.addfile(info, io.BytesIO(data))


class Source(unittest.TestCase):
    def test_only_the_kept_trees_are_read(self):
        self.assertTrue(source.kept(f"{TOP}/clang/lib/Driver/Driver.cpp"))
        self.assertTrue(source.kept(f"{TOP}/libunwind/include/libunwind.h"))
        self.assertFalse(source.kept(f"{TOP}/clang/test/Driver/x.c"))
        self.assertFalse(source.kept(f"{TOP}/libunwind/src/x.c"))
        self.assertFalse(source.kept(f"{TOP}/mlir/x.cpp"))
        self.assertFalse(source.kept(f"other/llvm/x.cpp"))

    def test_unpack_keeps_the_trees_and_refuses_a_way_out(self):
        with tempfile.TemporaryDirectory() as d:
            t = Path(d) / "l.tar.xz"
            tarball(t, [(f"{TOP}/llvm/CMakeLists.txt", b"a"), (f"{TOP}/llvm/test/x", b"b"),
                        (f"{TOP}/flang/x", b"c")])
            root = source.unpack(t, Path(d) / "o")
            self.assertEqual((root / "llvm/CMakeLists.txt").read_bytes(), b"a")
            self.assertFalse((root / "llvm/test").exists() or (root / "flang").exists())
            self.assertEqual(source.unpack(t, Path(d) / "o"), root)
            bad = Path(d) / "bad.tar.xz"
            tarball(bad, [(f"{TOP}/llvm/../../../escape", b"x")])
            with self.assertRaises(tarfile.FilterError):
                source.unpack(bad, Path(d) / "p")

    def test_the_amalgamation_is_taken_by_name(self):
        with tempfile.TemporaryDirectory() as d:
            z = Path(d) / "s.zip"
            with zipfile.ZipFile(z, "w") as w:
                for f in pins.SQLITE_FILES + ("extra.c",):
                    w.writestr(f"{pins.SQLITE_NAME}/{f}", f)
            got = source.amalgamation(z, Path(d) / "o")
            self.assertEqual(sorted(p.name for p in got), sorted(pins.SQLITE_FILES))
            self.assertFalse((Path(d) / "o/extra.c").exists())
            with zipfile.ZipFile(z, "w") as w:
                w.writestr(f"{pins.SQLITE_NAME}/sqlite3.c", "x")
            with self.assertRaises(SystemExit):
                source.amalgamation(z, Path(d) / "p")

    def test_the_pack_holds_the_work_files_in_order(self):
        with tempfile.TemporaryDirectory() as d:
            src = Path(d)
            for f in pins.SQLITE_FILES:
                (src / f).write_text(f)
            names = [n for n, _ in pack.files(None, src, ROOT / "userland/nonos_llvm/test")]
            self.assertEqual(names, sorted(names))
            self.assertIn("work/sqlite3.c", names)
            self.assertIn("work/memory.expected", names)
            self.assertFalse(any(n.startswith("llvm/") for n in names))
            with mock.patch.object(pack, "CARRIED", ("bin/x86_64-nonos-user.cfg",)):
                with self.assertRaises(SystemExit):
                    pack.files(d, src, ROOT / "userland/nonos_llvm/test")

    def test_the_pack_carries_what_testfixture_links_under_sqlite(self):
        with tempfile.TemporaryDirectory() as d:
            src, sq = Path(d) / "s", Path(d) / "q"
            src.mkdir()
            for f in pins.SQLITE_FILES:
                (src / f).write_text(f)
            for f in ("lib/libtcl8.6.a", "lib/libz.a", "lib/tclConfig.sh", "include/tcl.h", "include/zlib.h"):
                (sq / f).parent.mkdir(parents=True, exist_ok=True)
                (sq / f).write_text(f)
            names = [n for n, _ in pack.files(None, src, ROOT / "userland/nonos_llvm/test", sq)]
            self.assertEqual(names, sorted(names))
            self.assertEqual([n for n in names if n.startswith("sqlite/")],
                             ["sqlite/include/tcl.h", "sqlite/include/zlib.h",
                              "sqlite/lib/libtcl8.6.a", "sqlite/lib/libz.a"])
            (sq / "lib/libz.a").unlink()
            with self.assertRaises(SystemExit):
                pack.files(None, src, ROOT / "userland/nonos_llvm/test", sq)


if __name__ == "__main__":
    unittest.main()
