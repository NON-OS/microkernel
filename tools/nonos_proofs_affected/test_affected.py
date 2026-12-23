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
"""The reach of a change over a planted tree: a path dependency, a module
mounted by #[path] with its children, an include_str! file, a read after
CARGO_MANIFEST_DIR, a crate nested past userland/, and a whole top-level
directory read at run time, which counts as nothing."""

import tempfile
import unittest
from pathlib import Path
from unittest import mock

from . import affected, discover

TREE = {
    "lib/Cargo.toml": '[package]\nname = "lib"\n',
    "lib/src/lib.rs": "pub fn f() {}\n",
    "kern/src/gate/mod.rs": "mod part;\n",
    "kern/src/gate/part.rs": "",
    "kern/src/one.rs": "",
    "kern/table.txt": "",
    "u/a_proofs/Cargo.toml": '[package]\nname = "a"\n[dependencies]\nlib = { path = "../../lib" }\n',
    "u/a_proofs/src/lib.rs": (
        '#[path = "../../../kern/src/gate/mod.rs"]\nmod gate;\n'
        'const TREE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../kern");\n'),
    "u/b_proofs/Cargo.toml": '[package]\nname = "b"\n',
    "u/b_proofs/src/lib.rs": (
        '#[path = "../../../kern/src/one.rs"]\nmod one;\n'
        'const T: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../kern/table.txt"));\n'),
    "deep/x/c_proofs/Cargo.toml": '[package]\nname = "c"\n',
    "deep/x/c_proofs/src/lib.rs": "",
    "deep/x/c_proofs/fuzz/d_proofs/Cargo.toml": '[package]\nname = "d"\n',
}


class Reach(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name).resolve()
        for path, text in TREE.items():
            (self.root / path).parent.mkdir(parents=True, exist_ok=True)
            (self.root / path).write_text(text)

    def tearDown(self):
        self.tmp.cleanup()

    def names(self, *paths):
        hit = affected.reached(self.root, [self.root / p for p in paths])
        return sorted(c.name for c in hit)

    def test_every_proofs_crate_is_found_but_fuzz(self):
        self.assertEqual([c.name for c in discover.crates(self.root)],
                         ["c_proofs", "a_proofs", "b_proofs"])

    def test_each_kind_of_input_reaches_its_crate(self):
        self.assertEqual(self.names("lib/src/lib.rs"), ["a_proofs"])
        self.assertEqual(self.names("kern/src/gate/part.rs"), ["a_proofs"])
        self.assertEqual(self.names("kern/src/one.rs"), ["b_proofs"])
        self.assertEqual(self.names("kern/table.txt"), ["b_proofs"])
        self.assertEqual(self.names("deep/x/c_proofs/src/lib.rs"), ["c_proofs"])

    def test_a_file_no_crate_mounts_reaches_none(self):
        self.assertEqual(self.names("kern/README.md", "docs/x.md"), [])

    def test_a_directory_takes_what_is_below_it_and_no_neighbour(self):
        self.assertEqual(self.names("lib/src/new/deep/x.rs"), ["a_proofs"])
        self.assertEqual(self.names("lib"), ["a_proofs"])
        self.assertEqual(self.names("library/src/lib.rs"), [])
        self.assertEqual(self.names("docs/x.md", "kern/table.txt"), ["b_proofs"])


if __name__ == "__main__":
    unittest.main()


class TpmShell(unittest.TestCase):
    """A TPM crate runs directly only with both swtpm and tpm2-tools."""

    def run_with(self, present):
        from . import __main__ as runner
        root, crate = Path("/r"), Path("/r/u/tpm_proofs")
        with mock.patch.object(runner.shutil, "which", lambda t: t in present or None):
            return runner.command(root, crate, {crate})[0]

    def test_both_tools_run_cargo_and_either_missing_enters_the_shell(self):
        self.assertEqual(self.run_with({"swtpm", "tpm2_pcrextend"}), "cargo")
        self.assertEqual(self.run_with({"swtpm"}), "nix")
        self.assertEqual(self.run_with({"tpm2_pcrextend"}), "nix")
        self.assertEqual(self.run_with(set()), "nix")
