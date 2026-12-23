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

"""Every way a manifest can depend on STARKs is held to the pinned commit
(tools/nonos_starks/manifest.py): inline or in a table of its own, in any
order of keys, in any section. A dependency with no rev, or with a branch or a
tag beside it, is refused, and nonos-starks-sync writes each into shape."""

import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
TOOLS = os.path.dirname(HERE)
sys.path.insert(0, TOOLS)

from nonos_starks.manifest import URL, pinned, wrong  # noqa: E402

REV = "ab" * 20
OLD = "cd" * 20
GOOD = f'''[dependencies]
nox_verify = {{ version = "0.1", git = "{URL}", rev = "{REV}", features = ["fri8"] }}
other = {{ git = "https://example.org/x.git", branch = "main" }}
'''

# Each names STARKs and does not hold the commit; the tool can repair it.
LOOSE = {
    "no rev": f'[dependencies]\nx = {{ git = "{URL}" }}\n',
    "no rev, more keys": f'[dependencies]\nx = {{ git = "{URL}", features = ["fri8"] }}\n',
    "a branch": f'[dependencies]\nx = {{ git = "{URL}", branch = "main" }}\n',
    "a tag": f'[dependencies]\nx = {{ git = "{URL}", tag = "v1" }}\n',
    "an old rev": f'[dependencies]\nx = {{ git = "{URL}", rev = "{OLD}" }}\n',
    "a rev before git": f'[dependencies]\nx = {{ rev = "{OLD}", git = "{URL}", features = ["a"] }}\n',
    "a branch at the end": f'[dependencies]\nx = {{ git = "{URL}", features = ["a"], branch = "main" }}\n',
    "a branch beside the rev": f'[dependencies]\nx = {{ git = "{URL}", rev = "{REV}", branch = "main" }}\n',
    "a table": f'[dependencies.x]\ngit = "{URL}"\nfeatures = ["a"]\n\n[features]\na = []\n',
    "a table with a branch first": f'[dependencies.x]\nbranch = "main"\ngit = "{URL}"\n',
    "a table with an old rev": f'[build-dependencies.x]\ngit = "{URL}"\nrev = "{OLD}" # old\n[features]\n',
    "literal strings": f"[dev-dependencies]\nx = {{ git = '{URL}', branch = 'main' }}\n",
    "a target": f'[target."cfg(unix)".dependencies]\nx = {{ git = "{URL}" }}\n',
    "a workspace": f'[workspace.dependencies]\nx = {{ git = "{URL}" }}\n',
}

# And these it only refuses.
REFUSED = {
    "another spelling": f'[dependencies]\nx = {{ git = "https://github.com/non-os/starks", rev = "{REV}" }}\n',
    "ssh": f'[dependencies]\nx = {{ git = "ssh://git@github.com/NON-OS/STARKs.git", rev = "{REV}" }}\n',
    "a patch": f'[patch."{URL}"]\nx = {{ path = "../x" }}\n',
    "no TOML": "[dependencies\n",
}


class StarksPin(unittest.TestCase):
    def test_the_pinned_commit_passes_and_is_left_alone(self):
        self.assertEqual(wrong(GOOD, REV), [])
        self.assertEqual(sorted(pinned(GOOD, REV)), sorted(GOOD))
        self.assertEqual(wrong(pinned(GOOD, REV), REV), [])
        self.assertEqual(wrong(f'# git = "{URL}"\n[dependencies]\n', REV), [])

    def test_every_loose_dependency_is_refused_and_repaired(self):
        for name, text in LOOSE.items():
            with self.subTest(name):
                self.assertEqual(len(wrong(text, REV)), 1)
                fixed = pinned(text, REV)
                self.assertEqual(wrong(fixed, REV), [], fixed)
                self.assertEqual(pinned(fixed, REV), fixed, "written once")
                self.assertEqual("features" in fixed, "features" in text)

    def test_what_cannot_be_repaired_is_refused_after_the_sync_too(self):
        for name, text in REFUSED.items():
            with self.subTest(name):
                self.assertTrue(wrong(text, REV))
                self.assertTrue(wrong(pinned(text, REV), REV))

    def test_the_tool_refuses_a_tree_with_one(self):
        tool = [sys.executable, os.path.join(TOOLS, "nonos-starks-sync"), "--check", "--rev", REV]
        with tempfile.TemporaryDirectory() as root:
            for text, code in [(GOOD, 0), (LOOSE["no rev"], 1), (LOOSE["a table"], 1)]:
                with open(os.path.join(root, "Cargo.toml"), "w") as f:
                    f.write(text)
                run = subprocess.run([*tool, "--root", root], capture_output=True, text=True)
                self.assertEqual(run.returncode, code, run.stderr)


if __name__ == "__main__":
    unittest.main()
