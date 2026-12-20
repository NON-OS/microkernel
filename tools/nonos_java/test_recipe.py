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
"""The recipe builds the Zero VM: configure.args selects it with the libffi
libffi.sh builds and without the fallback linker, build.sh fills in every
@NAME@ of it, libffi is the release the CPython build pins and is refused
on another sha256, and vm.options holds only boolean -XX options."""

import os
import re
import tempfile
import unittest
from unittest import mock

from nonos_java import pins, tree

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
HERE = os.path.join(ROOT, "userland", "nonos_java")


def read(*path):
    with open(os.path.join(*path), encoding="utf-8") as f:
        return f.read()


class Configure(unittest.TestCase):
    def setUp(self):
        self.args = [a for a in read(HERE, "configure.args").splitlines() if a and not a.startswith("#")]

    def test_zero_with_libffi(self):
        self.assertEqual([a for a in self.args if a.startswith("--with-jvm-variants")], ["--with-jvm-variants=zero"])
        self.assertIn("--with-libffi=@LIBFFI@", self.args)
        self.assertIn("--disable-fallback-linker", self.args)

    def test_build_fills_every_name(self):
        build = read(HERE, "build.sh")
        for name in set(re.findall(r"@([A-Z_]+)@", "\n".join(self.args))):
            self.assertIn(f's|@{name}@|', build, name)
        self.assertIn('bash "$HERE/libffi.sh" "$LIBFFI"', build)


class Libffi(unittest.TestCase):
    def test_same_release_as_cpython(self):
        text = read(ROOT, "userland", "nonos_cpython", "build.sh")
        self.assertEqual(re.search(r"^LIBFFI=(\S+)$", text, re.MULTILINE).group(1), pins.LIBFFI_VERSION)
        self.assertEqual(re.search(r"^LIBFFI_SHA=(\S+)$", text, re.MULTILINE).group(1), pins.LIBFFI_SHA256)

    def test_url(self):
        self.assertEqual(pins.LIBFFI_URL,
                         "https://github.com/libffi/libffi/releases/download/v3.5.2/libffi-3.5.2.tar.gz")

    def test_refuses_wrong_sha(self):
        with tempfile.TemporaryDirectory() as cache:
            with open(os.path.join(cache, pins.LIBFFI_TARBALL), "wb") as f:
                f.write(b"not the release")
            with mock.patch.object(tree, "unpack") as unpacked, self.assertRaises(SystemExit):
                tree.libffi(os.path.join(cache, "out"), cache)
            unpacked.assert_not_called()


class Options(unittest.TestCase):
    def test_boolean_xx_options(self):
        lines = [a for a in read(HERE, "vm.options").splitlines() if a and not a.startswith("#")]
        self.assertTrue(lines)
        for line in lines:
            self.assertRegex(line, r"^-XX:[+-][A-Za-z]+$")
        self.assertIn("-XX:+PerfDisableSharedMem", lines)
        # Zero reads neither ImplicitNullChecks nor any diagnostic option.
        self.assertNotIn("-XX:+UnlockDiagnosticVMOptions", lines)



class BuildTools(unittest.TestCase):
    def test_dev_shell_has_what_configure_asks_for(self):
        shell = read(ROOT, "tools", "nix", "shell.nix")
        tools = shell[shell.index("tools = ["):shell.index("] ++ linuxOnly")]
        named = set(re.findall(r"(?m)^\s+pkgs\.([\w-]+)\s*$", tools))
        for tool in ("autoconf", "gnumake", "zip", "unzip"):
            self.assertIn(tool, named)
        building = read(HERE, "docs", "building.md")
        self.assertIn("(autoconf, make, zip, unzip)", building)


if __name__ == "__main__":
    unittest.main()
