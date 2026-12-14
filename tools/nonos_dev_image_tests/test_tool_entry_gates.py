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

"""Each tool of a registry entry against its Capsule.mk, and the two gates of
a development-only tool that the release checks do not read: the
nonos-dev-attest half of its cfg in baked_apps.rs and its feature in the
development-only list of tools/nix/config.nix. Run on the real tree and on a
copy with one revert planted, the ports of go-test and rustc-test among them."""

import io
import shutil
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

import check_tool_entry_gates as gates  # noqa: E402
from tool_entry_gates_selftest import PLANTS, copy, self_test  # noqa: E402


def quiet(fn, *args):
    with redirect_stdout(io.StringIO()):
        return fn(*args)


class ToolEntryGates(unittest.TestCase):
    def test_the_tree_holds_every_entry_to_its_capsule_and_gates(self):
        self.assertEqual(gates.problems(ROOT), [])

    def test_the_self_test_catches_every_plant(self):
        self.assertEqual(quiet(self_test, gates.check, ROOT), 0)

    def test_each_plant_is_one_problem_of_the_tool_it_names(self):
        tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, tmp)
        copy(ROOT, tmp)
        for what, rel, old, new in PLANTS:
            text = (tmp / rel).read_text()
            (tmp / rel).write_text(text.replace(old, new, 1))
            found = gates.problems(tmp)
            (tmp / rel).write_text(text)
            tool = what.split()[0]
            with self.subTest(what):
                self.assertEqual(len(found), 1, found)
                self.assertIn(f"tool.{tool}", found[0])

    def test_go_test_is_held_to_development_images_in_config_nix(self):
        from tool_entry_gates_scan import dev_features
        self.assertIn("nonos-capsule-go-test", dev_features(ROOT))
        self.assertIn("nonos-capsule-rustc-test", dev_features(ROOT))


if __name__ == "__main__":
    unittest.main()
