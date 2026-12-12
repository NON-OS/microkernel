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
"""The trust tree of a scoped seal (adr/0007-dev-set-scoped-tests.md), each in
a git tree of its own: prune removes and stages the records of what the image
does not carry, release_clean stops a release on a dev_only record and says
how to restore the tree, and a development seal with unchanged sources keeps
COMMIT while changed sources, git that cannot say, or a release, write HEAD."""

import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import capsules, dev_scope, enrolled  # noqa: E402

ROWS = json.loads((ROOT / "tools/nix/capsules.json").read_text())
ECHO = next(e for e in ROWS if e["slug"] == "echo")
OTHER = next(e for e in ROWS if not e["dev_only"])
RECORDED = "recorded-commit"


def records(e):
    return [e["cert"], e["manifest"], e["trailer"]]


def git(*args):
    return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", *args],
                          check=True, capture_output=True, text=True).stdout


class TrustTree(unittest.TestCase):
    def tree(self, paths):
        """A committed git tree holding the catalogue and `paths`, entered."""
        top = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.addCleanup(os.chdir, os.getcwd())
        (top / "tools/nix").mkdir(parents=True)
        (top / "tools/nix/capsules.json").write_text(json.dumps(ROWS))
        for p in paths:
            (top / p).parent.mkdir(parents=True, exist_ok=True)
            (top / p).write_text(RECORDED if p.endswith("COMMIT") else "record")
        os.chdir(top)
        git("init", "-q")
        git("add", "-A")
        git("commit", "-qm", "records")

    def test_prune_removes_and_stages_the_records_not_carried(self):
        self.tree(records(ECHO) + records(OTHER))
        with mock.patch.multiple(capsules, DEVELOPMENT=True, SCOPE={"sh"}):
            dev_scope.prune()
        self.assertEqual([p for p in records(ECHO) if os.path.exists(p)], [])
        self.assertEqual([p for p in records(OTHER) if not os.path.exists(p)], [])
        staged = git("diff", "--cached", "--name-status").splitlines()
        self.assertEqual(sorted(staged), sorted(f"D\t{p}" for p in records(ECHO)))

    def test_release_clean_names_a_dev_record_and_the_remedy(self):
        for kind in ("trailer", "cert", "manifest"):
            with self.subTest(kind=kind):
                self.tree(records(OTHER) + [ECHO[kind]])
                with self.assertRaises(SystemExit) as stop:
                    dev_scope.release_clean()
                for words in (ECHO[kind], "echo", "make seal PROFILE=",
                              "git restore --source=HEAD --staged --worktree nonos-data/trust",
                              "tools/nonos-dev-image"):
                    self.assertIn(words, str(stop.exception))

    def test_release_clean_returns_on_records_that_are_not_dev_only(self):
        self.tree(records(OTHER))
        self.assertIsNone(dev_scope.release_clean())

    def commit_after(self, development, same):
        """COMMIT after a seal whose check on the built bytes fails."""
        self.tree(["nonos-data/trust/COMMIT"])
        with mock.patch.multiple(capsules, DEVELOPMENT=development, ATTR="selftest-dev", SCOPE=None), \
                mock.patch.object(enrolled, "nix_build", return_value="/built"), \
                mock.patch.object(enrolled, "unchanged_since", return_value=same), \
                mock.patch.object(capsules, "enrolled", return_value=False), \
                mock.patch.object(capsules, "specs", return_value=[]):
            self.assertEqual(enrolled.current_capsules("step", "tools"), ("/built", False))
        return Path("nonos-data/trust/COMMIT").read_text().strip()

    def test_a_development_seal_with_unchanged_sources_keeps_commit(self):
        self.assertEqual(self.commit_after(True, True), RECORDED)

    def test_a_development_seal_with_changed_sources_writes_head(self):
        self.assertEqual(self.commit_after(True, False), git("rev-parse", "HEAD").strip())

    def test_git_that_cannot_say_writes_head(self):
        self.assertEqual(self.commit_after(True, None), git("rev-parse", "HEAD").strip())

    def test_a_release_seal_writes_head(self):
        self.assertEqual(self.commit_after(False, True), git("rev-parse", "HEAD").strip())
