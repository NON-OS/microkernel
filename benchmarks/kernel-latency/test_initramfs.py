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
"""The parts of the initramfs writer that read outside input: what `ldd`
prints, and the paths it names, which become directory and file entries.

    python3 -m unittest benchmarks/kernel-latency/test_initramfs.py"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import initramfs  # noqa: E402

LDD = """\tlinux-vdso.so.1 (0x00007ffd5a1f2000)
\tlibgcc_s.so.1 => /nix/store/abc-gcc-lib/lib/libgcc_s.so.1 (0x00007f1)
\tlibc.so.6 => /nix/store/def-glibc/lib/libc.so.6 (0x00007f2)
\t/nix/store/def-glibc/lib/ld-linux-x86-64.so.2 (0x00007f3)
\tlibc.so.6 => /nix/store/def-glibc/lib/libc.so.6 (0x00007f2)
"""


class Initramfs(unittest.TestCase):
    def test_ldd_paths_once_and_no_vdso(self):
        self.assertEqual(initramfs.shared_libs(LDD), [
            "/nix/store/abc-gcc-lib/lib/libgcc_s.so.1",
            "/nix/store/def-glibc/lib/libc.so.6",
            "/nix/store/def-glibc/lib/ld-linux-x86-64.so.2",
        ])

    def test_static_program_needs_nothing(self):
        self.assertEqual(initramfs.shared_libs("\tnot a dynamic executable\n"), [])

    def test_every_parent_comes_first_and_once(self):
        dirs = initramfs._dirs(["/a/b/c.so", "/a/b/d.so", "/a/e/f.so"])
        self.assertEqual(dirs, ["a", "a/b", "a/e"])

    def test_archive_holds_each_library_after_its_directory(self):
        with tempfile.TemporaryDirectory() as d:
            prog, lib, out = (os.path.join(d, n) for n in ("prog", "lib.so", "out.cpio"))
            for p, data in ((prog, b"\x7fELF prog"), (lib, b"\x7fELF lib")):
                with open(p, "wb") as f:
                    f.write(data)
            initramfs.build(prog, out, [lib])
            with open(out, "rb") as f:
                blob = f.read()
        name = lib.lstrip("/").encode()
        parent = os.path.dirname(lib).lstrip("/").encode()
        self.assertLess(blob.index(parent + b"\0"), blob.index(name + b"\0"))
        self.assertIn(b"\x7fELF lib", blob)
        self.assertTrue(blob.rstrip(b"\0").endswith(b"TRAILER!!!"))


if __name__ == "__main__":
    unittest.main()
