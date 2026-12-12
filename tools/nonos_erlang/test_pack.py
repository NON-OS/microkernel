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
"""The pack carries every regular file of the stage in the order of their
names, and refuses a stage with a link, a name the runner does not write
or a needed file missing."""

import io
import os
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

from nonos_erlang import pack
from nonos_ruby.carry import Refused


def stage(root, extra=()):
    for name in pack.NEEDED + tuple(extra):
        path = os.path.join(root, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(name.encode())


class Staged(unittest.TestCase):
    def setUp(self):
        self.root = tempfile.mkdtemp()
        self.addCleanup(lambda: __import__("shutil").rmtree(self.root))

    def test_every_file_in_name_order(self):
        stage(self.root, ("test/b_SUITE.beam", "test/a_SUITE_data/x"))
        names = [n for n, _ in pack.staged(self.root)]
        self.assertEqual(names, sorted(names))
        self.assertIn("test/a_SUITE_data/x", names)
        self.assertEqual(len(names), len(pack.NEEDED) + 2)

    def test_a_needed_file_missing(self):
        stage(self.root)
        os.remove(os.path.join(self.root, "cases.txt"))
        with self.assertRaisesRegex(Refused, "no cases.txt"):
            pack.staged(self.root)

    def test_a_link(self):
        stage(self.root)
        os.symlink("/etc/passwd", os.path.join(self.root, "test-link"))
        with self.assertRaisesRegex(Refused, "is a link"):
            pack.staged(self.root)

    def test_a_link_to_a_directory(self):
        stage(self.root)
        os.symlink(self.root, os.path.join(self.root, "lib", "loop"))
        with self.assertRaisesRegex(Refused, "is a link"):
            pack.staged(self.root)

    def test_a_name_the_runner_does_not_write(self):
        stage(self.root, ("test/" + "a" * 252,))
        with self.assertRaisesRegex(Refused, "not a name the runner writes"):
            pack.staged(self.root)


class Command(unittest.TestCase):
    def test_writes_the_pack_or_fails(self):
        with tempfile.TemporaryDirectory() as d:
            s = os.path.join(d, "stage")
            stage(s)
            out = os.path.join(d, "p.pack")
            with redirect_stdout(io.StringIO()) as printed:
                self.assertEqual(pack.main([out, "--stage", s]), 0)
            self.assertIn(f"{len(pack.NEEDED)} files", printed.getvalue())
            with open(out, "rb") as f:
                self.assertTrue(f.read().startswith(b"NRTPACK1"))
            os.remove(os.path.join(s, "inetrc"))
            with redirect_stderr(io.StringIO()) as err:
                self.assertEqual(pack.main([out + "2", "--stage", s]), 1)
            self.assertIn("no inetrc", err.getvalue())
            self.assertFalse(os.path.exists(out + "2"))


if __name__ == "__main__":
    unittest.main()
