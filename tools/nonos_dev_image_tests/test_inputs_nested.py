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

"""The development image stopped at capsules-dev: the build of the terminal was
not given userland/nonos_dev/templates/rust/src/main.rs, which `nonos dev
new` copies and templates.rs reads with include_str!. tools/nix/inputs.py
named the four template directories, then collapsed them into templates/,
and the nested crate templates/rust, excluded from the build, took its own
files back. The tests read the committed inputs.json the way
tools/nix/src.nix does and ask whether every file the Rust names of a build is in
the source the build is given."""

import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
INPUTS = json.loads((ROOT / "tools/nix/inputs.json").read_text())
TEMPLATES = "userland/capsule_terminal/src/command/builtin/dev/templates.rs"


def under(p, d):
    return p == d or p.startswith(d + "/")


def given(entry, path):
    """Whether the fileset of src.nix holds `path`: read (include less exclude,
    and never markdown), or named past both (md)."""
    if any(under(path, m) for m in entry["md"]):
        return True
    if path.endswith(".md"):
        return False
    read = any(under(path, i) for i in entry["include"])
    return read and not any(under(path, x) for x in entry["exclude"])


def named(source):
    """The files the include_str of a source! calls name, from the repo root."""
    here = (ROOT / source).parent
    text = (ROOT / source).read_text()
    found = []
    for lit in re.findall(r'"(\.\./[^"]+)"', text):
        p = (here / lit).resolve()
        if p.is_file():
            found.append(p.relative_to(ROOT).as_posix())
    return found


class NestedCrateFiles(unittest.TestCase):
    def test_the_terminal_names_every_template(self):
        files = named(TEMPLATES)
        langs = {f.split("/")[3] for f in files}
        self.assertEqual(langs, {"rust", "c", "go", "python"})
        self.assertIn("userland/nonos_dev/templates/rust/src/main.rs", files)

    def test_the_terminal_build_is_given_every_template(self):
        entry = INPUTS["userland/capsule_terminal"]
        for f in named(TEMPLATES):
            self.assertTrue(given(entry, f), f)


class NamedMarkdown(unittest.TestCase):
    """The image then stopped at pastel: getrandom 0.3 lib.rs reads
    `#![doc = include_str!("../README.md")]`, and its directory was already
    read whole, so the README, as markdown, was taken out of the build."""

    def test_pastel_is_given_the_readme_getrandom_reads(self):
        lib = ROOT / "userland/upstream-src/getrandom-0.3.1/src/lib.rs"
        self.assertIn('include_str!("../README.md")', lib.read_text())
        entry = INPUTS["userland/upstream-src/pastel"]
        self.assertTrue(given(entry, "userland/upstream-src/getrandom-0.3.1/README.md"))


if __name__ == "__main__":
    unittest.main()
