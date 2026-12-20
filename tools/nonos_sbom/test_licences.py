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
"""The licence of each crate in the bill comes from the manifest inside its
pinned tarball: an SPDX expression as written, a licence file by name, and a
crate that declares neither marked so, never left blank."""

import io
import os
import tarfile
import tempfile
import unittest

from nonos_sbom import licences


def crate(name, version, toml):
    """The bytes of a .crate: a gzip tar holding NAME-VERSION/Cargo.toml."""
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w:gz") as t:
        body = toml.encode()
        info = tarfile.TarInfo(f"{name}-{version}/Cargo.toml")
        info.size = len(body)
        t.addfile(info, io.BytesIO(body))
    return out.getvalue()


def bom(*names):
    return {"components": [
        {"type": "library", "name": n, "version": "1.0.0", "purl": f"pkg:cargo/{n}@1.0.0"} for n in names
    ] + [{"type": "framework", "name": "nixpkgs", "version": "abc"}]}


def write(root, rel, text):
    path = os.path.join(root, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


class LicenceTests(unittest.TestCase):
    def finish(self, crates, *names):
        return licences.finish(bom(*names), lambda n, v: crates.get(n))["components"]

    def test_an_spdx_expression_is_kept_as_written(self):
        c = crate("serde", "1.0.0", '[package]\nname = "serde"\nlicense = "MIT OR Apache-2.0"\n')
        got = self.finish({"serde": c}, "serde")
        self.assertEqual(got[0]["licenses"], [{"expression": "MIT OR Apache-2.0"}])

    def test_a_licence_file_is_named(self):
        c = crate("ring", "1.0.0", '[package]\nname = "ring"\nlicense-file = "LICENSE"\n')
        got = self.finish({"ring": c}, "ring")
        self.assertEqual(got[0]["licenses"], [{"license": {"name": "LicenseRef-file:LICENSE"}}])

    def test_a_crate_that_declares_nothing_is_marked(self):
        c = crate("bare", "1.0.0", '[package]\nname = "bare"\n')
        got = self.finish({"bare": c}, "bare")
        self.assertEqual(got[0]["licenses"], [{"license": {"name": "LicenseRef-undeclared"}}])

    def test_a_git_crate_and_a_flake_input_are_left_alone(self):
        got = self.finish({}, "nox_verify")
        self.assertNotIn("licenses", got[0])
        self.assertNotIn("licenses", got[1])

    def test_a_tarball_without_its_manifest_is_refused(self):
        c = crate("other", "1.0.0", '[package]\nname = "other"\nlicense = "MIT"\n')
        with self.assertRaises(licences.LicenceError):
            self.finish({"serde": c}, "serde")


class GitTreeTests(unittest.TestCase):
    """A git crate is read from its pinned tree: a licence the workspace
    lends it counts, and a crate the tree does not hold is refused."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        root = self.root = self.tmp.name
        write(root, "Cargo.toml", '[workspace]\nmembers = ["stark", "verify"]\n'
              '[workspace.package]\nversion = "0.1.0"\nlicense = "AGPL-3.0-or-later"\n')
        write(root, "stark/Cargo.toml", '[package]\nname = "stark"\n'
              'version.workspace = true\nlicense.workspace = true\n')
        write(root, "verify/Cargo.toml", '[package]\nname = "verify"\nversion = "0.2.0"\nlicense = "MIT"\n')
        write(root, "target/stark/Cargo.toml", '[package]\nname = "stark"\nversion = "0.1.0"\nlicense = "BUILD"\n')

    def tearDown(self):
        self.tmp.cleanup()

    def finish(self, name, version):
        b = {"components": [{"name": name, "version": version, "purl": f"pkg:cargo/{name}@{version}"}]}
        return licences.finish(b, lambda n, v: None, {f"{name}@{version}": self.root})["components"][0]

    def test_a_licence_the_workspace_lends_is_read(self):
        self.assertEqual(self.finish("stark", "0.1.0")["licenses"], [{"expression": "AGPL-3.0-or-later"}])

    def test_a_crate_with_its_own_licence_keeps_it(self):
        self.assertEqual(self.finish("verify", "0.2.0")["licenses"], [{"expression": "MIT"}])

    def test_a_version_the_tree_lacks_is_refused(self):
        with self.assertRaises(licences.LicenceError):
            self.finish("verify", "0.3.0")


if __name__ == "__main__":
    unittest.main()
