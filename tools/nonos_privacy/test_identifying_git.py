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
"""PV3 with --git: identities outside the allow list and dates off +0000 are findings."""

import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
sys.path.insert(0, str(Path(__file__).resolve().parent))

from test_identifying import pv3  # noqa: E402


@unittest.skipUnless(shutil.which("git"), "git not installed")
class Git(unittest.TestCase):
    def commit(self, repo, date, email):
        env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1",
                   GIT_AUTHOR_NAME="NONOS", GIT_AUTHOR_EMAIL=email, GIT_AUTHOR_DATE=date,
                   GIT_COMMITTER_NAME="NONOS", GIT_COMMITTER_EMAIL=email, GIT_COMMITTER_DATE=date)
        subprocess.run(["git", "-C", repo, "commit", "-q", "--allow-empty", "-m", "a change"],
                       env=env, check=True)

    def test_identity_and_time_zone(self):
        with tempfile.TemporaryDirectory() as repo:
            subprocess.run(["git", "init", "-q", repo], check=True)
            self.commit(repo, "2026-01-01T00:00:00+0000", "dev@nonos.invalid")
            allow = ["--no-local-hostname", "--allow-identity", "NONOS <dev@nonos.invalid>"]
            self.assertEqual(pv3("--git", repo, *allow)[0], 0)
            self.commit(repo, "2026-01-02T00:00:00+0200", "alice@example.com")
            code, out = pv3("--git", repo, *allow)
        self.assertEqual(code, 1, out)
        self.assertIn("author-identity: NONOS <alice@example.com>", out)
        self.assertIn("time-zone: author date 2026-01-02 00:00:00 +0200", out)
        self.assertIn("2 commits", out)

    def test_not_a_repository_exits_2(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(pv3("--git", d, "--no-local-hostname")[0], 2)


if __name__ == "__main__":
    unittest.main()
