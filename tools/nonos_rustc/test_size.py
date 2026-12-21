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
"""The sizes build.sh writes: rustc-test is a tool the kernel starts from
the pieces linked into it, held to the loader span and the kernel file,
not to ELF_MAX, which bounds an image read from user memory."""

import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from nonos_llvm.test_span import elf

ROOT = Path(__file__).resolve().parents[2]
BUILD = ROOT / "userland/nonos_rustc/build.sh"


class Sizes(unittest.TestCase):
    def test_rustc_test_is_measured_as_a_tool_and_rust_lld_as_a_program(self):
        build = BUILD.read_text()
        block = build[build.index("rc=0\n"):build.index('fail "sizes not measured"')]
        with tempfile.TemporaryDirectory() as out:
            Path(out, "bin").mkdir()
            elf(f"{out}/bin/rustc-test", (0, 60_000 * 4096))
            with open(f"{out}/bin/rust-lld", "wb") as f:
                f.truncate(16 * 1024 * 1024 + 1)
            script = 'py() { (cd "$ROOT/tools" && python3 -m "$@"); }\n' + block + "true\n"
            # The block needs bash and python3 alone: the bash this test finds
            # and the directory of the python running it, so the run is the
            # same in a dev shell and in a build sandbox with no /usr/bin.
            bash = shutil.which("bash")
            self.assertIsNotNone(bash, "no bash on PATH")
            path = os.pathsep.join(dict.fromkeys([os.path.dirname(bash), os.path.dirname(sys.executable)]))
            ran = subprocess.run([bash, "-euo", "pipefail", "-c", script], capture_output=True, text=True,
                                 env={"ROOT": str(ROOT), "OUT": out, "PATH": path})
            self.assertEqual(ran.returncode, 0, ran.stderr)
            sizes = Path(out, "sizes.txt").read_text().splitlines()
        self.assertTrue(sizes[0].startswith("rustc-test 60000 pages of PT_LOAD"), sizes)
        self.assertIn("within the 65536 of IMAGE_PAGES_MAX", sizes[0])
        self.assertTrue(sizes[1].startswith("rust-lld 16777217 bytes stripped, 1 over"), sizes)


if __name__ == "__main__":
    unittest.main()
