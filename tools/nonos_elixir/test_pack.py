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
"""The pack of elixir-test is the pack of erlang-test over its own stage:
every regular file in the order of their names, refused when a file
elixir-test needs is missing (the file list, the runner, the
applications Elixir starts or the helper of the test files) or a link is
in the stage; the command writes the pack and says what it holds."""

import io
import os
import shutil
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

from nonos_elixir import pack
from nonos_ruby.pack import MAGIC


def stage(root, extra=()):
    for name in pack.NEEDED + tuple(extra):
        path = os.path.join(root, name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(name.encode())


class Pack(unittest.TestCase):
    def setUp(self):
        self.root = tempfile.mkdtemp()
        self.addCleanup(lambda: shutil.rmtree(self.root))

    def run_pack(self):
        out, err = io.StringIO(), io.StringIO()
        target = os.path.join(self.root, "elixir-test.pack")
        with redirect_stdout(out), redirect_stderr(err):
            status = pack.main([target, "--stage", os.path.join(self.root, "stage")])
        return status, out.getvalue(), err.getvalue(), target

    def test_the_stage_is_packed_in_name_order(self):
        stage(os.path.join(self.root, "stage"), ("lib/elixir/test/elixir/a_test.exs",))
        status, out, _, target = self.run_pack()
        self.assertEqual(status, 0)
        self.assertIn(f"{len(pack.NEEDED) + 1} files", out)
        with open(target, "rb") as f:
            data = f.read()
        self.assertTrue(data.startswith(MAGIC))
        self.assertLess(data.index(b"bin/start_clean.boot"), data.index(b"lib/elixir/test/elixir/a_test.exs"))

    def test_each_needed_file_missing_is_refused(self):
        for need in pack.NEEDED:
            with self.subTest(need=need):
                shutil.rmtree(os.path.join(self.root, "stage"), ignore_errors=True)
                stage(os.path.join(self.root, "stage"))
                os.remove(os.path.join(self.root, "stage", need))
                status, _, err, _ = self.run_pack()
                self.assertEqual(status, 1)
                self.assertIn(f"no {need}", err)

    def test_a_link_is_refused(self):
        stage(os.path.join(self.root, "stage"))
        os.symlink("/etc/passwd", os.path.join(self.root, "stage", "lib", "link"))
        status, _, err, _ = self.run_pack()
        self.assertEqual(status, 1)
        self.assertIn("is a link", err)

    def test_the_needed_files_are_those_the_runner_and_helper_read(self):
        for name in ("files.txt", "suite/elixir_test.beam", "suite/erlang_test_sink.beam",
                     "lib/elixir/test/elixir/test_helper.exs", "lib/ex_unit/ebin/ex_unit.app"):
            self.assertIn(name, pack.NEEDED)


if __name__ == "__main__":
    unittest.main()
