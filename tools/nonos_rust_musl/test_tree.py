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
"""The toolchain tree from small stand-ins for the pinned downloads, kept in
a cache so nothing is fetched: the components of a rust dist tarball merged, the
musl loader and libgcc_s taken from Alpine-shaped packages, every program
naming the loader of musl pointed at /pkg/lib/ld-musl.so, and a download whose
sha256 is not its pin refused."""

import gzip
import hashlib
import io
import struct
import tarfile
import tempfile
import unittest
from unittest.mock import patch
from pathlib import Path

from nonos_rust_musl import elf_interp, tree

OLD = b"/lib/ld-musl-x86_64.so.1"


def elf(interp):
    """An ELF64 header, one PT_INTERP program header and the path it names."""
    path = interp + b"\0"
    head = bytearray(64)
    head[:6] = b"\x7fELF\x02\x01"
    struct.pack_into("<Q", head, 32, 64)
    struct.pack_into("<HH", head, 54, 56, 1)
    ph = bytearray(56)
    struct.pack_into("<I", ph, 0, elf_interp.PT_INTERP)
    struct.pack_into("<Q", ph, 8, 120)
    struct.pack_into("<Q", ph, 32, len(path))
    return bytes(head + ph) + path + b"rest"


def tar_bytes(files, comp="xz"):
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode=f"w:{comp}" if comp else "w") as t:
        for name, data in files.items():
            info = tarfile.TarInfo(name)
            info.size, info.mode = len(data), 0o755
            t.addfile(info, io.BytesIO(data))
    return buf.getvalue()


class Tree(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.cache = Path(self.tmp.name) / "cache"
        self.cache.mkdir()
        rustc = tar_bytes({"rustc-x/components": b"rustc\n", "rustc-x/rustc/bin/rustc": elf(OLD),
                           "rustc-x/rustc/lib/rustlib/manifest-rustc.in": b"file:bin/rustc\n",
                           "rustc-x/rustc/bin/plain": b"#!/bin/sh\n",
                           "rustc-x/rustc/lib/librustc_driver-test.so": b"driver"})
        # An apk: gzip members one after another, a control tar before the data.
        apk = gzip.compress(tar_bytes({".PKGINFO": b"pkgname = musl\n"}, None)[:-1024]) + \
            gzip.compress(tar_bytes({"lib/ld-musl-x86_64.so.1": b"\x7fELF loader"}, None))
        self.pins = []
        for name, data, take in (("rustc.tar.xz", rustc, "rust"),
                                 ("musl.apk", apk, ("lib/ld-musl-x86_64.so.1", "lib/ld-musl.so"))):
            (self.cache / name).write_bytes(data)
            self.pins.append((name, "http://unused.invalid/" + name, hashlib.sha256(data).hexdigest(), take))
        self.out = Path(self.tmp.name) / "out"

    def tearDown(self):
        self.tmp.cleanup()

    def test_the_tree_is_laid_out_and_points_at_the_drive(self):
        with patch("subprocess.run") as strip:
            done = tree.build(self.out, self.cache, self.pins)
        driver = self.out / "lib/librustc_driver-test.so"
        strip.assert_called_once_with(
            ["nix", "develop", "--command", "llvm-strip", "--strip-unneeded", str(driver)],
            check=True,
        )
        self.assertEqual(done, ["bin/rustc"])
        rustc = (self.out / "bin/rustc").read_bytes()
        off, size = elf_interp.interp(rustc)
        self.assertEqual(rustc[off:off + size], b"/pkg/lib/ld-musl.so" + b"\0" * (size - 19))
        self.assertEqual(len(rustc), len(elf(OLD)), "no offset moves")
        self.assertEqual((self.out / "lib/ld-musl.so").read_bytes(), b"\x7fELF loader")
        self.assertEqual((self.out / "bin/plain").read_bytes(), b"#!/bin/sh\n")
        self.assertFalse((self.out / "lib/rustlib/manifest-rustc.in").exists())

    def test_a_download_off_its_pin_is_refused(self):
        bad = [(n, u, "0" * 64, t) for n, u, _, t in self.pins]
        with self.assertRaisesRegex(SystemExit, "not the pinned"):
            tree.build(self.out, self.cache, bad)

    def test_another_interpreter_or_one_too_long_is_left_or_refused(self):
        self.assertIsNone(elf_interp.rewrite(elf(b"/lib/ld-linux.so.2"), OLD, b"/pkg/x"))
        self.assertIsNone(elf_interp.rewrite(b"#!/bin/sh\n", OLD, b"/pkg/x"))
        with self.assertRaisesRegex(ValueError, "does not fit"):
            elf_interp.rewrite(elf(OLD), OLD, b"/" + b"p" * 30)


if __name__ == "__main__":
    unittest.main()
