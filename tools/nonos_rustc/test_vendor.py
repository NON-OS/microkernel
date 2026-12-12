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
"""The vendored tarball depends on the files alone, and the spec the recipe
builds for is the one of the tree, held to what the recipe takes of it."""

import hashlib
import io
import json
import os
import tarfile
import tempfile
import unittest
from pathlib import Path

from nonos_rustc import pins, spec, vendor

ROOT = Path(__file__).resolve().parents[2]


def tree(base, mode, mtime):
    root = Path(base) / "vendor"
    (root / "a-1.0/src").mkdir(parents=True)
    (root / "a-1.0/src/lib.rs").write_text("pub fn f() {}\n")
    (root / "a-1.0/.cargo-checksum.json").write_text('{"files":{},"package":"00"}')
    for p in root.rglob("*"):
        if p.is_file():
            os.chmod(p, mode)
        os.utime(p, (mtime, mtime))
    return root


class Vendor(unittest.TestCase):
    def test_the_same_files_give_the_same_bytes(self):
        with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as b:
            one = vendor.tarball(tree(a, 0o600, 1_000_000))
            two = vendor.tarball(tree(b, 0o755, 2_000_000))
        self.assertEqual(hashlib.sha256(one).digest(), hashlib.sha256(two).digest())
        with tarfile.open(fileobj=io.BytesIO(one)) as t:
            names = t.getnames()
            self.assertEqual({m.mtime for m in t}, {0})
        self.assertEqual(names[0], "vendor")
        self.assertIn("vendor/a-1.0/src/lib.rs", names)
        self.assertEqual(names, sorted(names))

    def test_a_link_is_refused(self):
        with tempfile.TemporaryDirectory() as a:
            root = tree(a, 0o644, 0)
            os.symlink("/etc/passwd", root / "a-1.0/link")
            with self.assertRaises(SystemExit):
                vendor.tarball(root)

    def test_a_tarball_made_before_is_unpacked_only_at_its_pin(self):
        with tempfile.TemporaryDirectory() as a, tempfile.TemporaryDirectory() as crate:
            data = vendor.tarball(tree(a, 0o644, 0))
            made = Path(a) / "vendor.tar.gz"
            made.write_bytes(data)
            with self.assertRaises(SystemExit):
                vendor.vendor(crate, made)
            self.assertFalse((Path(crate) / "vendor").exists())
            pin = pins.VENDOR_SHA256
            try:
                pins.VENDOR_SHA256 = hashlib.sha256(data).hexdigest()
                self.assertEqual(vendor.vendor(crate, made), pins.VENDOR_SHA256)
            finally:
                pins.VENDOR_SHA256 = pin
            self.assertTrue((Path(crate) / "vendor/a-1.0/src/lib.rs").is_file())
            self.assertIn("vendored-sources", (Path(crate) / ".cargo/config.toml").read_text())

    def test_cargo_reads_the_vendor_directory_alone(self):
        self.assertIn('replace-with = "vendored-sources"', vendor.CONFIG)
        self.assertIn('directory = "vendor"', vendor.CONFIG)


class Spec(unittest.TestCase):
    def test_the_spec_of_the_tree_holds(self):
        self.assertEqual(spec.check(json.loads((ROOT / spec.SPEC).read_text())), [])

    def test_a_spec_with_dynamic_linking_or_another_vendor_is_refused(self):
        s = json.loads((ROOT / spec.SPEC).read_text())
        self.assertEqual(spec.check(dict(s, **{"dynamic-linking": True})), ["dynamic-linking"])
        self.assertEqual(spec.check(dict(s, vendor="unknown")), ["vendor"])

    def test_the_spec_is_carried_under_the_name_of_the_target(self):
        with tempfile.TemporaryDirectory() as d:
            out = spec.target_path(ROOT, d)
            self.assertEqual((out / f"{pins.TARGET}.json").read_bytes(), (ROOT / spec.SPEC).read_bytes())


if __name__ == "__main__":
    unittest.main()
