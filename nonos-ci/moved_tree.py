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
"""A made repository whose last commit deletes files and adds near copies of
them elsewhere, which git calls renames: what the tests of the scripts that
list changed files run on."""

import subprocess


def git(root, *args):
    return subprocess.run(["git", "-C", str(root), "-c", "user.name=t", "-c", "user.email=t",
                           "-c", "commit.gpgsign=false", *args],
                          check=True, capture_output=True, text=True).stdout


def moved(root, pairs):
    """Commit each old path of `pairs` on main, then on the branch unit the
    new one in its place, a line longer."""
    body = "".join(f"// line {i} of a file that moves\n" for i in range(40))
    git(root, "init", "-q", "-b", "main")
    git(root, "config", "diff.renames", "true")
    for old in pairs:
        (root / old).parent.mkdir(parents=True, exist_ok=True)
        (root / old).write_text(f"// {old}\n{body}")
    git(root, "add", "-A")
    git(root, "commit", "-q", "-m", "base")
    git(root, "checkout", "-q", "-b", "unit")
    for old, new in pairs.items():
        (root / new).parent.mkdir(parents=True, exist_ok=True)
        (root / new).write_text((root / old).read_text() + "// one more\n")
        (root / old).unlink()
    git(root, "add", "-A")
    git(root, "commit", "-q", "-m", "unit")
    assert git(root, "diff", "--name-only", "main").split() == sorted(pairs.values())
