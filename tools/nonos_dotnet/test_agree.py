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
"""agree.py over made package trees of the release of the pins."""

import os
import tempfile
import unittest

from nonos_dotnet import agree, pins as pinlib

PINS = pinlib.load()
V, C = PINS["release"]["version"], PINS["release"]["commit"]
ILC, AOT = "runtime.linux-musl-x64.microsoft.dotnet.ilcompiler", "microsoft.netcore.app.runtime.nativeaot.linux-musl-x64"
SPEC = ('<?xml version="1.0"?><package xmlns="http://schemas.microsoft.com/packaging/2013/05/nuspec.xsd">'
        '<metadata><id>{id}</id><version>{v}</version>'
        '<repository type="git" url="https://github.com/dotnet/dotnet" commit="{c}" /></metadata></package>')


def tree(root, spec=None, ilc=None, versions=None, drop=()):
    dirs = {}
    for name in PINS["packages"]:
        d = dirs[name] = os.path.join(root, name)
        os.makedirs(os.path.join(d, "tools"))
        with open(os.path.join(d, name + ".nuspec"), "w", encoding="utf-8") as f:
            f.write((spec or {}).get(name, SPEC.format(id=name, v=V, c=C)))
    with open(os.path.join(dirs[ILC], agree.ILC), "wb") as f:
        f.write(ilc if ilc is not None else b"\0" + f"{V}-servicing.1.2+{C}".encode() + b"\0")
    with open(os.path.join(dirs[AOT], "Microsoft.NETCore.App.versions.txt"), "w", encoding="ascii") as f:
        f.write(versions if versions is not None else f"{C}\n{V}\n")
    native = os.path.join(dirs[AOT], agree.RID, "native")
    os.makedirs(native)
    for n in agree.NATIVE:
        if n not in drop:
            open(os.path.join(native, n), "w").close()
    return dirs


class Problems(unittest.TestCase):
    def run_over(self, **kw):
        with tempfile.TemporaryDirectory() as root:
            return agree.problems(PINS, tree(root, **kw))

    def test_the_packages_of_the_pins_agree(self):
        self.assertEqual(self.run_over(), [])

    def test_a_nuspec_of_another_package_is_refused(self):
        bad = self.run_over(spec={ILC: SPEC.format(id="runtime.linux-x64.Microsoft.DotNet.ILCompiler", v=V, c=C)})
        self.assertEqual(bad, [f"{ILC}: the nuspec names runtime.linux-x64.Microsoft.DotNet.ILCompiler"])

    def test_a_nuspec_of_another_version_is_refused(self):
        bad = self.run_over(spec={AOT: SPEC.format(id=AOT, v="10.0.12", c=C)})
        self.assertEqual(bad, [f"{AOT}: the nuspec is of 10.0.12, the pin of {V}"])

    def test_a_nuspec_of_another_commit_is_refused(self):
        bad = self.run_over(spec={AOT: SPEC.format(id=AOT, v=V, c="0" * 40)})
        self.assertEqual(bad, [f"{AOT}: the nuspec is of the commit {'0' * 40}"])

    def test_a_nuspec_that_is_not_xml_is_refused(self):
        bad = self.run_over(spec={ILC: "<pack"})
        self.assertEqual(len(bad), 1)
        self.assertTrue(bad[0].startswith(f"{ILC}: the nuspec is not XML: "), bad)

    def test_an_ilc_of_another_commit_is_refused(self):
        bad = self.run_over(ilc=f"{V}+{'1' * 40}".encode())
        self.assertEqual(bad, [f"ilc does not carry {V}+{C}"])

    def test_an_ilc_of_a_longer_version_is_refused(self):
        self.assertTrue(self.run_over(ilc=f"1{V}+{C}".encode()))

    def test_a_pack_of_another_commit_is_refused(self):
        self.assertEqual(self.run_over(versions=f"{'2' * 40}\n{V}\n"), [f"the NativeAOT pack is of {'2' * 40} {V}"])

    def test_a_pack_without_an_archive_the_link_reads_is_refused(self):
        bad = self.run_over(drop=("libSystem.Native.a",))
        self.assertEqual(bad, ["the NativeAOT pack lacks native/libSystem.Native.a"])


if __name__ == "__main__":
    unittest.main()
