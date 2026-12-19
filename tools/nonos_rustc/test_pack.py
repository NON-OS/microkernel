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
"""The pack of rustc-test: the toolchain under rust/, the crate under
work/rg/ without its build output, the test files under work/."""

import gzip
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

from nonos_rustc import pack

ROOT = Path(__file__).resolve().parents[2]
DRIVE = ROOT / "userland/nonos_rustc/drive"
TEST = ROOT / "userland/nonos_rustc/test"


def put(root, *names):
    for n in names:
        p = Path(root) / n
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(n)


class Pack(unittest.TestCase):
    def test_names(self):
        with tempfile.TemporaryDirectory() as tc, tempfile.TemporaryDirectory() as crate:
            put(tc, "lib/rustlib/x86_64-unknown-linux-musl/lib/libstd.rlib", "lib/rustlib/x86_64-nonos-user/target.json")
            put(crate, "Cargo.lock", ".cargo/config.toml", "vendor/a-1.0/src/lib.rs", "target/release/rg")
            names = [n for n, _ in pack.files(tc, crate, TEST)]
        self.assertEqual(names, sorted(names))
        for n in ("rust/lib/rustlib/x86_64-unknown-linux-musl/lib/libstd.rlib", "rust/lib/rustlib/x86_64-nonos-user/target.json", "work/rg/Cargo.lock",
                  "work/rg/.cargo/config.toml", "work/rg/vendor/a-1.0/src/lib.rs", "work/hello.rs",
                  "work/hello.expected", "work/fixture/sub/b.txt", "work/search.expected"):
            self.assertIn(n, names)
        self.assertFalse([n for n in names if n.startswith("work/rg/target")])

    def test_the_linux_reference_carries_no_toolchain(self):
        with tempfile.TemporaryDirectory() as crate:
            put(crate, "Cargo.lock")
            names = [n for n, _ in pack.files(None, crate, TEST)]
        self.assertFalse([n for n in names if n.startswith("rust/")])

    def test_a_missing_test_file_is_refused(self):
        with tempfile.TemporaryDirectory() as crate, tempfile.TemporaryDirectory() as test:
            put(crate, "Cargo.lock")
            put(test, "hello.rs")
            with self.assertRaises(SystemExit):
                pack.files(None, crate, test)

    def test_a_link_is_refused(self):
        with tempfile.TemporaryDirectory() as crate:
            put(crate, "Cargo.lock")
            os.symlink("/etc/passwd", Path(crate) / "passwd")
            with self.assertRaises(SystemExit):
                pack.files(None, crate, TEST)

    def test_the_pack_is_gzipped_the_same_each_time(self):
        # 281 MiB of toolchain does not fit the loader span of 256 MiB.
        with tempfile.TemporaryDirectory() as crate, tempfile.TemporaryDirectory() as out:
            put(crate, "Cargo.lock")
            for n in ("a", "b"):
                self.assertEqual(pack.main([f"{out}/{n}", "--crate", crate, "--test", str(TEST)]), 0)
            raw = Path(out, "a").read_bytes()
            self.assertEqual(raw, Path(out, "b").read_bytes())
            self.assertEqual(raw[:2], b"\x1f\x8b")
            inner = gzip.decompress(raw)
        self.assertTrue(inner.startswith(b"NRTPACK1"))
        self.assertIn(b"work/rg/Cargo.lock", inner)

    def test_the_runner_writes_a_stream_and_refuses_a_bad_one(self):
        with tempfile.TemporaryDirectory() as out:
            exe = Path(out) / "unpack-test"
            subprocess.run(["rustc", "--edition", "2024", "--test", str(DRIVE / "unpack.rs"), "-o", str(exe)],
                           cwd=ROOT, check=True, capture_output=True)
            ran = subprocess.run([str(exe)], capture_output=True, text=True)
        self.assertEqual(ran.returncode, 0, ran.stdout + ran.stderr)
        self.assertIn("test result: ok. 3 passed; 0 failed", ran.stdout)


if __name__ == "__main__":
    unittest.main()
