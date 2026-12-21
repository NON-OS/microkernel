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
"""The ring 0 count helpers tools/nonos-tcb and the report share, over
planted files: which lines are code, which dep-info sources are the
kernel's, which dep-info is the library's, and when the budget holds."""

import io
import os
import sys
import tempfile
import time
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "ratchets"))
import budget  # noqa: E402
import ring0  # noqa: E402

SOURCE = """// a comment
fn a() {}

/* a block
   still the block */
/* one line */
fn b() {} // trailing
    // indented comment
"""


class Ring0(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = Path(self.dir.name)
        (self.root / "src" / "m").mkdir(parents=True)
        (self.root / "src" / "m" / "a.rs").write_text(SOURCE)

    def tearDown(self):
        self.dir.cleanup()

    def test_code_lines_skip_blanks_and_comments(self):
        f = self.root / "src" / "m" / "a.rs"
        self.assertEqual(ring0.code_line_numbers(f), {2, 7})
        self.assertEqual(ring0.code_lines(f), 2)

    def test_depinfo_keeps_kernel_rust_only(self):
        d = self.root / "k.d"
        d.write_text(f"out: src/m/a.rs {self.root}/src/m/a.rs src/m/x.S /reg/lib.rs\n")
        self.assertEqual(ring0.depinfo_sources(d, self.root),
                         [(self.root / "src" / "m" / "a.rs").resolve()])

    def test_newest_depinfo_is_the_library(self):
        deps = self.root / "deps"
        deps.mkdir()
        lib = deps / "nonos_kernel-1.d"
        lib.write_text("out: " + " ".join(f"src/f{i}.rs" for i in range(70)) + "\n")
        time.sleep(0.01)
        (deps / "nonos_kernel-2.d").write_text("out: src/main.rs src/lib.rs\n")
        self.assertEqual(ring0.newest_depinfo(deps), lib)
        os.utime(lib, (1, 1))
        self.assertEqual(ring0.newest_depinfo(deps), lib)


class Budget(unittest.TestCase):
    def held(self, value, text, grows_ok=False):
        with tempfile.NamedTemporaryFile("w", suffix=".txt", delete=False) as f:
            f.write(text)
        try:
            with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
                return budget.held("t", value, Path(f.name), grows_ok)
        finally:
            os.unlink(f.name)

    def test_ring0_may_only_shrink(self):
        self.assertEqual(self.held(100, "100\n"), 0)
        self.assertEqual(self.held(99, "100\n"), 0)
        self.assertEqual(self.held(101, "100\n"), 1)

    def test_a_count_that_may_only_grow(self):
        self.assertEqual(self.held(101, "100\n", grows_ok=True), 0)
        self.assertEqual(self.held(99, "100\n", grows_ok=True), 1)

    def test_baseline_not_a_number(self):
        self.assertEqual(self.held(1, "many\n"), 2)


if __name__ == "__main__":
    unittest.main()
