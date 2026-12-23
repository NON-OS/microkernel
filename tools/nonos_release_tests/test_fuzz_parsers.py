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
"""Every reader of untrusted bytes the parser table of fuzz/README.md names is
fuzzed every night (SEC-3): the table is read by its target column, and only
a pair of code spans that is a real target counts."""

import importlib.util
import os
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("fuzz_targets", os.path.join(HERE, "..", "..", "nonos-ci", "fuzz_targets.py"))
fuzz_targets = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(fuzz_targets)

PARSED = {("userland/kernel_proofs", "syscall_gate"), ("userland/edid_proofs", "edid"),
          ("userland/tls_proofs", "tls_cert"), ("userland/tls_proofs", "tls_record"),
          ("userland/edid_proofs", "edid_ext")}
TREE = PARSED | {("userland/other", "outside"), ("userland/edid_proofs", "unnamed")}
TEXT = f"""# Fuzzing

| crate | note |
|---|---|
| `userland/other` `outside` | another table, not read |

{fuzz_targets.PARSERS}

| input | reader | target |
|---|---|---|
| syscall number | `src/syscall/abi` decode | `userland/kernel_proofs` `syscall_gate` |
| monitor EDID | `nonos_edid` base block | `userland/edid_proofs` `edid` |
| TLS chain and records | `nonos_tls` | `userland/tls_proofs` `tls_cert`, `tls_record` |
| two crates | `x` | `userland/other` `edid_ext`, `userland/edid_proofs` `edid_ext` |
| a reader with no target yet | `src/x.rs` | `userland/none` `none` |

## Running one by hand
| after | the table | `userland/other` `outside` |
"""


class ParserTable(unittest.TestCase):
    def test_only_the_target_column_of_the_parser_table_is_read(self):
        self.assertEqual(fuzz_targets.parser_targets(TEXT, TREE), PARSED)
        self.assertEqual(fuzz_targets.parser_targets(TEXT, set()), set())

    def test_one_crate_heads_every_target_after_it(self):
        found = fuzz_targets.parser_targets(TEXT, TREE)
        self.assertIn(("userland/tls_proofs", "tls_record"), found)
        self.assertNotIn(("userland/other", "edid_ext"), found)
        self.assertNotIn(("userland/edid_proofs", "unnamed"), found)

    def test_a_page_without_the_table_names_nothing(self):
        self.assertEqual(fuzz_targets.parser_targets("# Fuzzing\n", TREE), set())


if __name__ == "__main__":
    unittest.main()
