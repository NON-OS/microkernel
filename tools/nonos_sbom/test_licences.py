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
import tarfile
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


if __name__ == "__main__":
    unittest.main()
