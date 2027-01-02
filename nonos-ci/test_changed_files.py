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
"""Each script that asks git for the files a unit changed is given a unit that
deletes files and adds near copies elsewhere. It must see the new paths, and
the old ones too unless it asks for added and changed files alone."""

import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[1]
for folder in ("nonos-ci", "scripts", "tools/doc_cite", "tools/extraction", "tools/proofs", "."):
    sys.path.insert(0, str(ROOT / folder))

import check_changed  # noqa: E402
import check_tool_suites  # noqa: E402
import doc_cite  # noqa: E402
import lint_changed  # noqa: E402
import mounted_by  # noqa: E402
from moved_tree import moved  # noqa: E402
from tools.nonos_capsule_check import check as capsule_check  # noqa: E402

PAIRS = {"docs/old.md": "docs/new.md", "src/old.rs": "src/new.rs", "a/Cargo.toml": "b/Cargo.toml"}
LISTS = re.compile(r"git diff [^)\n]*--name-only[^)\n]*")


class Lists(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.root = Path(d.name).resolve()
        moved(self.root, PAIRS)

    def holds(self, script):
        commands = LISTS.findall((ROOT / script).read_text())
        self.assertTrue(commands, script)
        for command in commands:
            got = subprocess.run(["bash", "-c", f"base=main; {command}"], cwd=self.root, check=True,
                                 capture_output=True, text=True).stdout.split()
            suffix = [s for s in (".md", ".rs", "Cargo.toml") if f"*{s}" in command]
            want = {n for n in PAIRS.values() if n.endswith(tuple(suffix))}
            if "--diff-filter=AM" not in command:
                want |= {o for o in PAIRS if o.endswith(tuple(suffix))}
            self.assertEqual(set(got), want, command)

    def test_the_local_checks_see_both_paths_of_a_move(self):
        self.holds("nonos-ci/local-checks.sh")

    def test_the_page_check_sees_a_moved_page(self):
        self.holds("nonos-ci/check-docs.sh")

    def test_the_strict_lint_sees_a_moved_source(self):
        self.assertEqual(lint_changed.changed(self.root, "main"), sorted(PAIRS.values()))

    def test_the_suites_that_read_a_moved_file_are_found_by_both_paths(self):
        self.assertEqual(check_tool_suites.changed(self.root, "main"), sorted([*PAIRS, *PAIRS.values()]))

    def test_the_capsule_that_lost_a_file_is_checked(self):
        self.assertEqual(sorted(capsule_check.changed(self.root, "main")),
                         sorted(self.root / p for p in [*PAIRS, *PAIRS.values()]))

    def test_the_extraction_of_a_moved_source_is_rebuilt(self):
        with mock.patch.object(check_changed, "ROOT", self.root):
            self.assertEqual(check_changed.changed("main"), (["src/new.rs", "src/old.rs"], []))

    def test_the_crates_that_mounted_a_moved_file_are_named(self):
        with mock.patch.object(mounted_by, "ROOT", str(self.root)):
            self.assertEqual(sorted(mounted_by.changed("main")),
                             sorted(str(self.root / p) for p in [*PAIRS, *PAIRS.values()]))

    def test_the_citations_of_a_moved_page_are_checked(self):
        self.assertEqual(doc_cite.changed_pages(self.root, "main"), ["docs/new.md"])


if __name__ == "__main__":
    unittest.main()
