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

"""The documentation audit generated-family rule. Run with
python3 -m unittest discover -s tools/doc_audit -p 'test_*.py'."""

import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import doc_audit  # noqa: E402

GEN = "tools/gen/make.py"
HEADED = "//! A generated module.\npub fn f() {}\n"
BARE = "pub fn f() {}\n"


class Family(unittest.TestCase):
    def tree(self, files):
        """Writes `files` (path to text) under a fresh root and returns the
        root and the list of paths, all taken as tracked."""
        d = tempfile.mkdtemp()
        for p, text in files.items():
            f = Path(d) / p
            f.parent.mkdir(parents=True, exist_ok=True)
            f.write_text(text)
        return Path(d), sorted(files)

    def audit(self, files, tracked=None):
        root, paths = self.tree(files)
        return doc_audit.findings(tracked if tracked is not None else paths, root)

    def base(self, marker=GEN):
        return {
            GEN: "# the generator\n",
            "fam/README.md": "# A family\n\ngenerated: do not edit\n",
            "fam/.generated": marker + "\n",
            "fam/a/Cargo.toml": "",
            "fam/a/src/lib.rs": HEADED,
        }

    def test_family_crate_passes_on_the_family_readme(self):
        self.assertEqual(self.audit(self.base())["no-readme"], [])

    def test_nested_crate_passes(self):
        files = self.base()
        files["fam/x/y/Cargo.toml"] = ""
        self.assertEqual(self.audit(files)["no-readme"], [])

    def test_marker_naming_a_missing_script_does_not_pass(self):
        self.assertEqual(self.audit(self.base("tools/gen/absent.py"))["no-readme"], ["fam/a"])

    def test_marker_naming_an_untracked_script_does_not_pass(self):
        files = self.base()
        tracked = [p for p in sorted(files) if p != GEN]
        self.assertEqual(self.audit(files, tracked)["no-readme"], ["fam/a"])

    def test_marker_naming_a_non_script_does_not_pass(self):
        files = self.base("fam/README.md")
        self.assertEqual(self.audit(files)["no-readme"], ["fam/a"])

    def test_marker_outside_tools_does_not_pass(self):
        files = self.base("fam/a/src/lib.rs")
        self.assertEqual(self.audit(files)["no-readme"], ["fam/a"])

    def test_marker_without_a_family_readme_does_not_pass(self):
        files = self.base()
        del files["fam/README.md"]
        self.assertEqual(self.audit(files)["no-readme"], ["fam/a"])

    def test_hand_written_crate_beside_a_family_still_fails(self):
        files = self.base()
        files["other/b/Cargo.toml"] = ""
        self.assertEqual(self.audit(files)["no-readme"], ["other/b"])

    def test_generator_outside_the_audited_area_counts(self):
        files = self.base()
        root, paths = self.tree(files)
        audited = [p for p in paths if p.startswith("fam/")]
        self.assertEqual(doc_audit.findings(audited, root, everything=paths)["no-readme"], [])
        self.assertEqual(doc_audit.findings(audited, root)["no-readme"], ["fam/a"])

    def test_family_still_fails_no_header(self):
        files = self.base()
        files["fam/a/src/lib.rs"] = BARE
        found = self.audit(files)
        self.assertEqual(found["no-readme"], [])
        self.assertEqual(found["no-header"], ["fam/a/src/lib.rs"])


if __name__ == "__main__":
    unittest.main()
