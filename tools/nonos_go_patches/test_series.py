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
"""The Go patch series of userland/nonos_go applies in order. Most of what it
changes are files it creates itself (runtime/os_nonos.go, syscall/*_nonos.go,
the nonos targets), so every hunk on such a file is applied, in series order,
onto an empty tree: a patch cut against an older version of an earlier one
fails here, without the Go source and before any build. The files it
changes in the Go tree itself are left to the build (build.sh)."""

import os
import re
import subprocess
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PATCHES = os.path.join(ROOT, "userland", "nonos_go", "patches")


def series(directory=PATCHES):
    """(name, text) of each patch, in the order build.sh applies them."""
    names = sorted(n for n in os.listdir(directory) if n.endswith(".patch"))
    return [(n, open(os.path.join(directory, n), encoding="utf-8").read()) for n in names]


def parts(text):
    """The per-file diffs of one patch: (path, diff, created)."""
    out = []
    for d in re.split(r"(?m)^(?=diff --git )", text):
        m = re.match(r"diff --git a/(\S+) b/(\S+)", d)
        if m:
            body = d.split("\n-- \n")[0]
            out.append((m.group(2), body, "\nnew file mode " in body.split("@@")[0]))
    return out


def own_files(patches):
    """The files the series creates."""
    return {p for _, t in patches for p, _, made in parts(t) if made}


def failures(patches):
    """Each (patch, file) whose hunks do not apply onto the series so far."""
    own, bad = own_files(patches), []
    with tempfile.TemporaryDirectory() as tree:
        for name, text in patches:
            for path, diff, _ in parts(text):
                if path not in own:
                    continue
                r = subprocess.run(["patch", "-p1", "-s", "-f", "--no-backup-if-mismatch"],
                                   input=diff, text=True, cwd=tree, capture_output=True)
                if r.returncode != 0:
                    bad.append((name, path))
    return bad


class Series(unittest.TestCase):
    def test_every_hunk_on_a_file_the_series_creates_applies_in_order(self):
        patches = series()
        self.assertGreater(len(patches), 10)
        self.assertIn("src/runtime/os_nonos.go", own_files(patches))
        self.assertEqual(failures(patches), [])

    def test_a_patch_cut_against_an_older_version_fails(self):
        made = ("diff --git a/src/x_nonos.go b/src/x_nonos.go\nnew file mode 100644\n"
                "--- /dev/null\n+++ b/src/x_nonos.go\n@@ -0,0 +1,2 @@\n+a\n+b\n")
        stale = ("diff --git a/src/x_nonos.go b/src/x_nonos.go\n--- a/src/x_nonos.go\n"
                 "+++ b/src/x_nonos.go\n@@ -1,2 +1,2 @@\n-a\n-c\n+a\n+d\n")
        self.assertEqual(failures([("0001", made), ("0002", stale)]), [("0002", "src/x_nonos.go")])


if __name__ == "__main__":
    unittest.main()
