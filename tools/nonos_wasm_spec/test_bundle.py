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
"""The bundle of the suite: every .json and the modules its "module" commands
load, nothing else; read back whole; the magic the driver reads."""

import json
import tempfile
import unittest
from pathlib import Path

from nonos_wasm_spec import bundle

ROOT = Path(__file__).resolve().parent.parent.parent


def suite(d, commands):
    (d / "a.json").write_text(json.dumps({"source_filename": "a.wast", "commands": commands}))
    for name in ("a.0.wasm", "a.1.wasm", "a.2.wat"):
        (d / name).write_bytes(b"\0asm" + name.encode())


class Bundle(unittest.TestCase):
    def test_json_and_loaded_modules_only(self):
        with tempfile.TemporaryDirectory() as t:
            d = Path(t)
            suite(d, [{"type": "module", "line": 1, "filename": "a.0.wasm"},
                      {"type": "assert_invalid", "line": 2, "filename": "a.1.wasm"},
                      {"type": "assert_malformed", "line": 3, "filename": "a.2.wat"}])
            got = bundle.unpack(bundle.write(str(d), str(d / "out.bundle")))
            self.assertEqual(sorted(got), ["a.0.wasm", "a.json"])
            self.assertEqual(got["a.0.wasm"], b"\0asma.0.wasm")
            self.assertEqual(bundle.unpack((d / "out.bundle").read_bytes()), got)

    def test_a_module_outside_the_directory_is_refused(self):
        with tempfile.TemporaryDirectory() as t:
            d = Path(t)
            suite(d, [{"type": "module", "line": 1, "filename": "../a.0.wasm"}])
            with self.assertRaisesRegex(ValueError, "not a file beside it"):
                bundle.files(str(d))

    def test_cut_short_and_foreign_refused(self):
        blob = bundle.pack({"a.json": b"{}"})
        with self.assertRaises(ValueError):
            bundle.unpack(blob[:-1])
        with self.assertRaises(ValueError):
            bundle.unpack(b"NOT" + blob)

    def test_the_driver_reads_the_same_magic(self):
        rust = (ROOT / "userland/capsule_wasm_spec/src/bundle.rs").read_text()
        self.assertIn('const MAGIC: &[u8] = b"' + bundle.MAGIC.decode().replace("\n", "\\n") + '";', rust)


if __name__ == "__main__":
    unittest.main()
