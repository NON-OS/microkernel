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
"""A lane is picked by a page or a file of a nested crate only when its tests
can read it: tools/nix/src.nix runs the same tests without the others."""

import json
import tempfile
import unittest
from pathlib import Path

from . import affected

CRATE = "[package]\n"
NEAR = "[package]\n[dependencies]\nnear = { path = \"../../near\" }\n"
NAMES = '#![doc = include_str!("../README.md")]\nconst G: &str = include_str!("../../../near/fuzz/GUIDE.md");\n'
TREE = {"u/a_proofs/Cargo.toml": NEAR, "u/a_proofs/src/lib.rs": NAMES, "u/a_proofs/README.md": "",
        "u/a_proofs/NOTES.md": "", "near/Cargo.toml": CRATE, "near/src/lib.rs": "", "near/README.md": "",
        "near/data/case.bin": "", "near/pages/one.md": "", "near/fuzz/Cargo.toml": CRATE, "near/fuzz/GUIDE.md": "",
        "near/fuzz/README.md": "", "near/fuzz/seed.rs": "", "near/fuzzy.rs": ""}
ENTRY = {"include": ["near", "u/a_proofs"], "exclude": ["near/fuzz"], "signed": [],
         "md": ["near/fuzz/GUIDE.md", "near/pages", "u/a_proofs/README.md"]}


class Given(unittest.TestCase):
    def picked(self, path, table=None, lib=NAMES):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d).resolve()
            tree = {**TREE, "u/a_proofs/src/lib.rs": lib}
            tree["tools/nix/inputs.json"] = json.dumps({"u/a_proofs": ENTRY} if table is None else table)
            for name, text in tree.items():
                (root / name).parent.mkdir(parents=True, exist_ok=True)
                (root / name).write_text(text)
            return bool(affected.reached(root, [root / path]))

    def test_what_the_tests_can_read_picks_the_lane(self):
        for path in ("u/a_proofs/src/lib.rs", "near/src/lib.rs", "near/data/case.bin", "near/src/gone.rs",
                     "near/fuzzy.rs", "near/Cargo.toml"):
            self.assertTrue(self.picked(path), path)

    def test_a_page_no_source_names_and_a_nested_crate_do_not(self):
        for path in ("near/README.md", "u/a_proofs/NOTES.md", "near/fuzz/README.md", "near/fuzz/seed.rs",
                     "near/fuzz/Cargo.toml"):
            self.assertFalse(self.picked(path), path)

    def test_a_page_a_source_names_or_the_table_gives_does(self):
        for path in ("u/a_proofs/README.md", "near/fuzz/GUIDE.md", "near/pages/one.md", "near/pages/new.md"):
            self.assertTrue(self.picked(path), path)
        self.assertTrue(self.picked("u/a_proofs/README.md", {"u/a_proofs": {**ENTRY, "md": []}}), "named, not listed")

    def test_a_test_that_names_a_nested_crate_reads_all_of_it_but_its_pages(self):
        lib = 'const F: &str = "../../near/fuzz";\n'
        self.assertTrue(self.picked("near/fuzz/seed.rs", lib=lib))
        self.assertFalse(self.picked("near/fuzz/README.md", lib=lib))

    def test_a_crate_the_table_does_not_list_counts_everything(self):
        for path in ("near/README.md", "near/fuzz/seed.rs"):
            self.assertTrue(self.picked(path, {}), path)


if __name__ == "__main__":
    unittest.main()
