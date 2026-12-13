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
"""held.py over a kept OUT, a fetch that fails and the executable file, and
the unpacking of the command line, over made packages."""

import os
import stat
import tempfile
import unittest
from unittest import mock

from nonos_dotnet import __main__ as cli, agree, held, tree
from nonos_dotnet.test_held import made


class Kept(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = self.dir.name
        self.nupkg = os.path.join(self.root, "p.nupkg")
        self.out = os.path.join(self.root, "out")
        self.pin = made(self.nupkg)

    def tearDown(self):
        self.dir.cleanup()

    def kept(self):
        return held.package(self.pin, self.out, self.root, self.nupkg)

    def test_a_kept_tree_of_another_pin_is_refused(self):
        self.kept()
        self.pin = dict(self.pin, sha256="0" * 64)
        with self.assertRaisesRegex(ValueError, "not unpacked"):
            self.kept()

    def test_a_kept_tree_with_a_changed_file_is_refused(self):
        self.kept()
        with open(os.path.join(self.out, "tools", "ilc"), "wb") as f:
            f.write(b"\x7fELG")
        with self.assertRaisesRegex(ValueError, "not unpacked"):
            self.kept()

    def test_a_kept_tree_with_a_link_is_refused(self):
        self.kept()
        ilc = os.path.join(self.out, "tools", "ilc")
        os.rename(ilc, os.path.join(self.root, "ilc"))
        os.symlink(os.path.join(self.root, "ilc"), ilc)
        with self.assertRaisesRegex(ValueError, "not unpacked"):
            self.kept()

    def test_a_link_is_named_by_its_kind(self):
        os.symlink(self.nupkg, os.path.join(self.root, "link"))
        self.assertEqual(tree.entry(os.path.join(self.root, "link"), "link"), "other link\n")

    def test_a_fetch_that_fails_leaves_no_directory(self):
        work = os.path.join(self.root, "work")
        pin = dict(self.pin, url="file://" + os.path.join(self.root, "absent.nupkg"))
        with self.assertRaises(OSError):
            held.held_package(pin, work)
        self.assertEqual(os.listdir(work), [])

    def test_a_name_made_executable_is_kept(self):
        held.package(self.pin, self.out, self.root, self.nupkg, ("tools/ilc",))
        self.assertEqual(stat.S_IMODE(os.stat(os.path.join(self.out, "tools", "ilc")).st_mode), 0o755)
        os.remove(self.nupkg)
        self.assertEqual(held.package(self.pin, self.out, self.root, self.nupkg, ("tools/ilc",)), self.out)

    def test_fetch_makes_ilc_of_the_ilc_package_alone_executable(self):
        names = ("microsoft.netcore.app.ref", agree.ILC_PACKAGE)
        given = os.path.join(self.root, "given")
        os.makedirs(given)
        pins = {"packages": {}}
        for name in names:
            url = f"https://api.nuget.org/v3-flatcontainer/{name}/1.0.0/{name}.1.0.0.nupkg"
            pins["packages"][name] = dict(made(os.path.join(given, os.path.basename(url))), url=url)
        dirs = cli.unpacked(pins, self.out, self.root, given)
        mode = lambda n: stat.S_IMODE(os.stat(os.path.join(dirs[n], agree.ILC)).st_mode)
        self.assertEqual((mode(names[0]), mode(names[1])), (0o644, 0o755))

    def test_a_store_command_that_fails_is_refused(self):
        err = cli.subprocess.CalledProcessError(1, ["nix", "hash", "path"])
        with mock.patch.object(cli.store, "held", side_effect=err), \
                mock.patch("sys.stderr") as stderr, mock.patch("sys.stdout"):
            self.assertEqual(cli.main(["store"]), 1)
        text = "".join(c.args[0] for c in stderr.write.call_args_list)
        self.assertIn("nonos_dotnet store: refused", text)


if __name__ == "__main__":
    unittest.main()
