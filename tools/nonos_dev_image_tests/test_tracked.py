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

"""tools/nonos-dev-image copies every file the checkout holds as source into
its build tree. A tracked file deleted in the checkout and not yet committed
is no longer held, so the list leaves it out; a list that named it made the
copy fail on a file that was not there. A file the copy keeps its own, the
trust set once the copy has one, is added by name only when the copy holds
it. The list is taken here from a git
repository made for the test, with a file deleted, one untracked and one
ignored."""

import os
import subprocess
import tempfile
import unittest
from pathlib import Path

from test_features import load


def git(repo, *args):
    subprocess.run(["git", *args], cwd=repo, check=True, capture_output=True)


class Tracked(unittest.TestCase):
    def setUp(self):
        self.t = load()
        self.dir = tempfile.TemporaryDirectory()
        repo = Path(self.dir.name)
        git(repo, "init", "-q")
        for name in ("kept.rs", "deleted.rs", ".gitignore"):
            (repo / name).write_text("x\n" if name != ".gitignore" else "ignored.rs\n")
        git(repo, "add", ".")
        git(repo, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "base")
        (repo / "deleted.rs").unlink()
        (repo / "untracked.rs").write_text("x\n")
        (repo / "ignored.rs").write_text("x\n")
        self.t.ROOT = self.t.paths.ROOT = repo

    def tearDown(self):
        self.dir.cleanup()

    def test_a_file_deleted_and_not_committed_is_left_out(self):
        self.assertEqual(sorted(self.t.tracked()), [".gitignore", "kept.rs", "untracked.rs"])

    def test_every_file_listed_exists(self):
        for rel in self.t.tracked():
            self.assertTrue(os.path.lexists(self.t.ROOT / rel), rel)

    def test_only_files_the_copy_holds_are_added_by_name(self):
        with tempfile.TemporaryDirectory() as copy:
            copy = Path(copy)
            (copy / "kept.rs").write_text("x\n")
            self.t.paths.TREE = copy
            listed = self.t.tracked()
            self.assertIn("untracked.rs", listed)
            self.assertEqual(self.t.in_copy(listed), ["kept.rs"])

    def test_the_copy_commits_each_name_as_it_is(self):
        """A name the ignore rules cover is committed when the checkout tracks
        it, and a name git would read as a pattern is only a name."""
        root = self.t.ROOT
        (root / "tools/nix").mkdir(parents=True)
        (root / "tools/nix/source-date-epoch").write_text("1766448000\n")
        (root / ":!ignored.rs").write_text("x\n")
        git(root, "add", "-f", "ignored.rs")
        with tempfile.TemporaryDirectory() as copy:
            self.t.paths.TREE = Path(copy)
            self.t.sync()
            self.t.commit()
            held = subprocess.run(["git", "ls-tree", "-r", "--name-only", "HEAD"], cwd=copy,
                                  check=True, capture_output=True, text=True).stdout.split("\n")[:-1]
        self.assertEqual(sorted(held), sorted(self.t.tracked()))
        self.assertIn("ignored.rs", held)


if __name__ == "__main__":
    unittest.main()
