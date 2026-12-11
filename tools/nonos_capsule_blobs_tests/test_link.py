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

"""tools/nonos-kernel-link: `record` keeps every file the link line names and
the line itself, the output by place, and leaves an empty output; `replay`
gives the linker the same line with the recorded files, the new output and
the extra objects at the end, and a response file is read in."""

import importlib.machinery
import importlib.util
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = os.path.join(os.path.dirname(HERE), "nonos-kernel-link")


def load():
    loader = importlib.machinery.SourceFileLoader("nonos_kernel_link", TOOL)
    spec = importlib.util.spec_from_loader("nonos_kernel_link", loader)
    mod = importlib.util.module_from_spec(spec)
    loader.exec_module(mod)
    return mod


class Link(unittest.TestCase):
    def test_record_then_replay_gives_the_linker_the_same_line(self):
        mod, tmp = load(), Path(tempfile.mkdtemp())
        (tmp / "a.o").write_bytes(b"object")
        (tmp / "k.ld").write_text("SECTIONS {}")
        (tmp / "rsp").write_text(f"-L\n{tmp}/gone\n")
        out, kernel = tmp / "rec", tmp / "build" / "kernel"
        kernel.parent.mkdir()
        mod.record(out, ["-flavor", "gnu", str(tmp / "a.o"), f"--script={tmp / 'k.ld'}", f"@{tmp / 'rsp'}",
                         "-o", str(kernel)])
        self.assertEqual(kernel.read_bytes(), b"", "an empty output where rustc expects one")
        (tmp / "a.o").unlink()
        linker = tmp / "linker"
        linker.write_text(f"#!{sys.executable}\nimport json, sys\n"
                          f"json.dump(sys.argv[1:], open({str(tmp / 'args.json')!r}, 'w'))\n")
        linker.chmod(0o755)
        mod.replay(out, str(linker), tmp / "new", [tmp / "piece.o"])
        args = json.loads((tmp / "args.json").read_text())
        self.assertEqual(args[:2], ["-flavor", "gnu"])
        self.assertEqual(Path(args[2]).read_bytes(), b"object", "the recorded copy, not the gone original")
        self.assertTrue(args[3].startswith("--script=") and Path(args[3][9:]).read_text() == "SECTIONS {}")
        self.assertEqual(args[4:], ["-L", f"{tmp}/gone", "-o", str(tmp / "new"), str(tmp / "piece.o")])


if __name__ == "__main__":
    unittest.main()
