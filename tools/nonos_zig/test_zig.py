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
"""The pin names one release and its tarball; the unpack keeps every member
inside the tree and refuses links and escapes; a cached tarball whose
sha256 is not the pinned one is refused before anything is unpacked."""

import io
import os
import re
import shutil
import subprocess
import tarfile
import tempfile
import unittest
from unittest import mock

from nonos_zig import pins, toolchain

NAME, TARBALL, URL, SHA256 = pins.release("Linux", "x86_64")
CAPSULES_NIX = os.path.join(os.path.dirname(__file__), "..", "nix", "capsules.nix")


def tarball(path, members):
    with tarfile.open(path, "w:xz") as t:
        for name, data, kind in members:
            info = tarfile.TarInfo(name)
            info.type = kind
            info.mode = 0o755
            if kind == tarfile.SYMTYPE:
                info.linkname = "/etc/passwd"
                t.addfile(info)
            else:
                info.size = len(data)
                t.addfile(info, io.BytesIO(data))


class Pin(unittest.TestCase):
    def test_one_release_for_each_build_machine(self):
        names = set()
        for system, machine in pins.RELEASES:
            name, tarball, url, sha = pins.release(system, machine)
            self.assertIn(pins.VERSION, name)
            self.assertEqual(tarball, f"{name}.tar.xz")
            self.assertEqual(url, f"https://ziglang.org/download/{pins.VERSION}/{tarball}")
            self.assertRegex(sha, r"^[0-9a-f]{64}$")
            names.add(name)
        self.assertEqual(len({sha for _, sha in pins.RELEASES.values()}), len(pins.RELEASES))
        self.assertEqual(names, {"zig-x86_64-linux-0.17.1", "zig-aarch64-macos-0.17.1"})

    def test_a_mac_takes_the_macos_build(self):
        name, _, _, sha = pins.release("Darwin", "arm64")
        self.assertEqual(name, "zig-aarch64-macos-0.17.1")
        self.assertEqual(sha, "75f1bc7a1e9852f17ec9a0c1895f767c4ec56d46bc8a834920eece1d0359dd8d")
        self.assertEqual(pins.release("Linux", "x86_64")[0], "zig-x86_64-linux-0.17.1")

    def test_a_machine_with_no_pin_is_refused_by_name(self):
        with self.assertRaises(SystemExit) as e:
            pins.release("Linux", "riscv64")
        self.assertIn("no Zig release is pinned for Linux riscv64", str(e.exception))
        self.assertIn("Darwin arm64", str(e.exception))

    def test_this_machine_is_asked(self):
        with mock.patch("platform.system", return_value="Darwin"), mock.patch("platform.machine", return_value="arm64"):
            self.assertEqual(pins.release()[0], "zig-aarch64-macos-0.17.1")

    def test_the_flake_fetches_what_is_pinned(self):
        with open(CAPSULES_NIX) as f:
            nix = f.read()
        for system, machine in pins.RELEASES:
            name, tarball, url, sha = pins.release(system, machine)
            host = name[len("zig-"):-len(f"-{pins.VERSION}")]
            self.assertIn(f'{host} = pkgs.fetchurl {{\n      url = "{url}";\n      sha256 = "{sha}";', nix)


@unittest.skipIf(shutil.which("nix-instantiate") is None, "needs nix-instantiate on PATH")
class FlakeHost(unittest.TestCase):
    """zigHost of capsules.nix, evaluated by nix for each build machine of
    the flake: the tarball name it gives is the one pins.py pins there."""

    def host(self, darwin, aarch64):
        with open(CAPSULES_NIX) as f:
            expr = re.search(r"^  zigHost =\n(.*?);\n", f.read(), re.M | re.S).group(1)
        stub = f"{{ stdenv.hostPlatform = {{ isDarwin = {str(darwin).lower()}; isAarch64 = {str(aarch64).lower()}; }}; }}"
        out = subprocess.run(["nix-instantiate", "--eval", "-E", f"let pkgs = {stub}; in {expr}"],
                             check=True, capture_output=True, text=True).stdout.strip()
        return f"zig-{out.strip(chr(34))}-{pins.VERSION}"

    def test_each_build_machine_takes_its_pin(self):
        self.assertEqual(self.host(True, True), pins.release("Darwin", "arm64")[0])
        self.assertEqual(self.host(False, False), pins.release("Linux", "x86_64")[0])

    def test_a_machine_with_no_pin_takes_the_x86_64_linux_one(self):
        self.assertEqual(self.host(False, True), pins.release("Linux", "x86_64")[0])


class Unpack(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = self.dir.name

    def tearDown(self):
        self.dir.cleanup()

    def make(self, members):
        path = os.path.join(self.root, "z.tar.xz")
        tarball(path, members)
        return path

    def test_tree_and_zig(self):
        path = self.make([(f"{NAME}/zig", b"\x7fELF", tarfile.REGTYPE),
                          (f"{NAME}/lib/std/std.zig", b"//", tarfile.REGTYPE)])
        zig = toolchain.unpack(path, os.path.join(self.root, "out"), NAME)
        self.assertTrue(os.access(zig, os.X_OK))
        self.assertTrue(os.path.isfile(os.path.join(os.path.dirname(zig), "lib/std/std.zig")))
        self.assertEqual(zig, toolchain.unpack(path, os.path.join(self.root, "out"), NAME))

    def test_refuses_link(self):
        path = self.make([(f"{NAME}/zig", b"", tarfile.SYMTYPE)])
        with self.assertRaises(SystemExit):
            toolchain.unpack(path, os.path.join(self.root, "out"), NAME)

    def test_refuses_other_root(self):
        path = self.make([("elsewhere/zig", b"x", tarfile.REGTYPE)])
        with self.assertRaises(SystemExit):
            toolchain.unpack(path, os.path.join(self.root, "out"), NAME)

    def test_refuses_escape(self):
        path = self.make([(f"{NAME}/../../escaped", b"x", tarfile.REGTYPE)])
        with self.assertRaises(SystemExit):
            toolchain.unpack(path, os.path.join(self.root, "out"), NAME)
        self.assertFalse(os.path.exists(os.path.join(self.root, "escaped")))

    def test_refuses_wrong_sha(self):
        cache = os.path.join(self.root, "cache")
        os.makedirs(cache)
        with open(os.path.join(cache, TARBALL), "wb") as f:
            f.write(b"not the release")
        linux = mock.patch.object(pins, "release", return_value=(NAME, TARBALL, URL, SHA256))
        with linux, mock.patch.object(toolchain, "unpack") as unpacked, self.assertRaises(SystemExit):
            toolchain.toolchain(os.path.join(self.root, "out"), cache)
        unpacked.assert_not_called()

    def test_fetches_the_release_of_this_machine(self):
        mac = pins.release("Darwin", "arm64")
        out, cache = os.path.join(self.root, "out"), os.path.join(self.root, "cache")
        with mock.patch("platform.system", return_value="Darwin"), mock.patch("platform.machine", return_value="arm64"), \
                mock.patch.object(toolchain, "fetch", return_value="t.tar.xz") as fetched, \
                mock.patch.object(toolchain, "unpack", return_value="zig") as unpacked:
            self.assertEqual(toolchain.toolchain(out, cache), "zig")
        fetched.assert_called_once_with(cache, mac[1], mac[2], mac[3])
        unpacked.assert_called_once_with("t.tar.xz", out, mac[0])


if __name__ == "__main__":
    unittest.main()
