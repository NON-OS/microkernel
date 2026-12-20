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
"""The budget of a change over a planted repository: a module that grows,
one that shrinks, a file added, one removed and one moved, comments and blank lines
not counted, a file outside `src/` ignored, and `block` failing only a
change that grows."""

import io
import subprocess
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

from . import delta

GIT = ["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"]


def commit(root, files):
    for path, text in files.items():
        p = root / path
        if text is None:
            p.unlink()
            continue
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text)
    subprocess.run(GIT + ["add", "-A"], cwd=root, check=True)
    subprocess.run(GIT + ["commit", "-q", "-m", "c"], cwd=root, check=True)
    return subprocess.run(["git", "rev-parse", "HEAD"], cwd=root, capture_output=True,
                          text=True, check=True).stdout.strip()


class Delta(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = Path(self.dir.name)
        subprocess.run(["git", "init", "-q"], cwd=self.root, check=True)
        self.base = commit(self.root, {
            "src/mem/a/x.rs": "fn a() {}\nfn b() {}\n",
            "src/net/b/y.rs": "// note\n\nfn c() {}\n",
            "src/net/b/gone.rs": "fn d() {}\n",
            "docs/p.md": "text\n"})

    def tearDown(self):
        self.dir.cleanup()

    def test_per_module(self):
        commit(self.root, {"src/mem/a/x.rs": "fn a() {}\n", "src/net/b/y.rs": "fn c() {}\nfn e() {}\n",
                           "src/net/b/gone.rs": None, "src/net/b/new.rs": "/* x */\nfn f() {}\n",
                           "docs/p.md": "more\nlines\n"})
        self.assertEqual(delta.deltas(self.root, self.base),
                         {"mem/a": (2, 1), "net/b": (2, 3)})

    def test_moved_file_counts_on_both_sides(self):
        body = "fn a() {}\nfn b() {}\nfn c() {}\n"
        base = commit(self.root, {"src/mem/a/deep/x.rs": body, "src/mem/a/deep/mod.rs": "mod x;\n"})
        commit(self.root, {"src/mem/a/deep/x.rs": None, "src/mem/a/deep/mod.rs": None,
                           "src/mem/a/deep.rs": body})
        self.assertEqual(delta.deltas(self.root, base), {"mem/a": (4, 3)})

    def test_block_fails_only_growth(self):
        commit(self.root, {"src/net/b/y.rs": "fn c() {}\nfn e() {}\n"})
        with redirect_stdout(io.StringIO()):
            self.assertEqual(delta.run(self.root, self.base, block=False), 0)
            self.assertEqual(delta.run(self.root, self.base, block=True), 1)
        commit(self.root, {"src/mem/a/x.rs": "", "src/net/b/y.rs": "fn c() {}\n"})
        with redirect_stdout(io.StringIO()):
            self.assertEqual(delta.run(self.root, self.base, block=True), 0)


if __name__ == "__main__":
    unittest.main()
