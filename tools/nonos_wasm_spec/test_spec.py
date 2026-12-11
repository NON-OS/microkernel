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
"""spec-test.log lines read by their source, the last verdict kept, and
NONOS held against Linux by name; a log with no assertion refused."""

import io
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

from nonos_wasm_spec import __main__ as cli, spec

LINUX = ("i32.wast:10\t|\ti32.0.wasm add(1, 2)\t=>\t\tOK: 3\n"
         "i32.wast:11\t|\ti32.0.wasm div_s(1, 0)\t=>\t\tOK: trap integer divide by zero\n"
         "f32.wast:7\t|\tf32.0.wasm nearest(0.5)\t=>\t\tFAIL: 1, should be: 0\n")
NONOS = ("i32.wast:10\t|\ti32.0.wasm add(1, 2)\t=>\t\tOK: 3\n"
         "i32.wast:11\t|\ti32.0.wasm div_s(1, 0)\t=>\t\tFAIL: <Crashed>, should be: trap integer divide by zero\n"
         "f32.wast:7\t|\tf32.0.wasm nearest(0.5)\t=>\t\tOK: 0\n")


class Spec(unittest.TestCase):
    def test_lines_read_by_source(self):
        self.assertEqual(spec.read(LINUX), {"i32.wast:10": "ok", "i32.wast:11": "ok", "f32.wast:7": "fail"})
        self.assertEqual(spec.read("noise\n" + LINUX.splitlines()[0] + "\n"), {"i32.wast:10": "ok"})

    def test_nonos_held_against_linux(self):
        r = spec.compare(spec.read(LINUX), spec.read(NONOS))
        self.assertEqual(r["ok"], {"nonos": 2, "linux": 2})
        self.assertEqual(r["lost"], ["i32.wast:11"])
        self.assertEqual(r["gained"], ["f32.wast:7"])
        self.assertTrue(spec.lines(r)[0].startswith("wasm spec: NONOS 2 ok of 3, Linux 2"))

    def test_the_command_refuses_an_empty_log(self):
        with tempfile.TemporaryDirectory() as d:
            lin, non, empty = (Path(d) / n for n in ("l", "n", "e"))
            lin.write_text(LINUX)
            non.write_text(NONOS)
            empty.write_text("boot noise\n")
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(cli.main(["compare", str(lin), str(non)]), 0)
            self.assertIn("lost i32.wast:11", out.getvalue())
            self.assertEqual(cli.main(["compare", str(lin), str(empty)]), 1)


if __name__ == "__main__":
    unittest.main()
