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
and the wheel of pip packed and signed with the throwaway anchor of the copy, and nothing read from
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
            commands = nonos_dev_drive.commands(tree, "/sysroot", "rust nightly-2026-01-16")
            rt = tree.resolve() / "target/dev/rust-startup"
            self.assertEqual(commands[:2], [
                ["nix", "build", ".#nonos-rt", "--out-link", str(rt)],
                ["nix", "develop", "--command", "python3", "-m", "tools.nonos_rust_sysroot",
                 "/sysroot", "--rt", str(rt / "nonos_rt.o")],
            ])
            build, pack = commands[2:]
            packer = tree.resolve() / "tools/nonos-drive-pack"
            self.assertEqual(build, [
                "nix", "develop", "--command", "cargo", "build", "--release",
                "--manifest-path", str(packer / "Cargo.toml"),
                "--target-dir", str(packer / "target"),
            ])
            self.assertEqual(pack[0], str(packer / "target/release/nonos-drive-pack"))
            self.assertEqual(pack[1:3], ["/sysroot", str(tree.resolve() / "target/dev/pkg-rust.img")])
            keys = [pack[i + 1] for i, w in enumerate(pack) if w.startswith("--sign-")]
            self.assertEqual(len(keys), 2)
            for k in keys:
                self.assertTrue(k.startswith(str(tree.resolve() / ".keys")), k)
            self.assertIn("--serial", pack)

    def test_pips_wheel_goes_to_python_wheels(self):
        with tempfile.TemporaryDirectory() as d:
            wheels = Path(d) / "lib/python3.14/wheels"
            wheels.mkdir(parents=True)
            with self.assertRaisesRegex(SystemExit, "0 pip wheels"):
                nonos_dev_drive.adds(d)
            whl = wheels / "pip-26.2.2-py3-none-any.whl"
            whl.write_bytes(b"PK")
            with self.assertRaisesRegex(SystemExit, "0 zips of the test suite"):
                nonos_dev_drive.adds(d)
            suite = Path(d) / "lib/python314-tests.zip"
            suite.write_bytes(b"PK")
            extra = nonos_dev_drive.adds(d)
            self.assertEqual(extra, ["--add", f"python/wheels/{whl.name}={whl}",
                                     "--add", f"python/{suite.name}={suite}"])
            backend = wheels / "setuptools-84.2.1-py3-none-any.whl"
            backend.write_bytes(b"PK")
            extra = nonos_dev_drive.adds(d)
            self.assertEqual(extra, ["--add", f"python/wheels/{whl.name}={whl}",
                                     "--add", f"python/wheels/{backend.name}={backend}",
                                     "--add", f"python/{suite.name}={suite}"])
            pack = nonos_dev_drive.commands(Path(d) / "tree", "/sysroot", "rust", extra)[-1]
            self.assertEqual(pack[-len(extra):], extra)

    def test_a_key_outside_the_copy_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            tree = Path(d) / "tree"
            (tree / ".keys").mkdir(parents=True)
            (tree / ".keys/nonos_trust_anchor_ed25519.seed").symlink_to(Path(d) / "real.seed")
            with self.assertRaisesRegex(SystemExit, "outside the copy"):
                nonos_dev_drive.commands(tree, "/sysroot", "rust")


if __name__ == "__main__":
    unittest.main()
