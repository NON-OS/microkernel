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
"""tools/nonos-source-asset takes a recipe by its package from the
catalogue, and says whether the sources lock pins what the run gave. Run:
python3 -m unittest discover -s tools/nonos_market_catalogue -t tools"""

import importlib.machinery
import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

TOOL = Path(__file__).resolve().parents[1] / "nonos-source-asset"


def load():
    loader = importlib.machinery.SourceFileLoader("nonos_source_asset", str(TOOL))
    spec = importlib.util.spec_from_loader("nonos_source_asset", loader)
    mod = importlib.util.module_from_spec(spec)
    loader.exec_module(mod)
    return mod


TOOL_MOD = load()
ROW = {"B": "ab" * 32, "S": "1024"}


class SourceAssetTool(unittest.TestCase):
    def test_a_recipe_is_found_by_its_package_among_source_recipes_alone(self):
        apps = [{"kind": "alpine", "package": "x"}, {"kind": "source", "package": "x", "n": 1},
                {"kind": "source", "package": "y"}, "z"]
        with tempfile.TemporaryDirectory() as d:
            at = Path(d) / "c.json"
            at.write_text(json.dumps({"apps": apps}))
            self.assertEqual(TOOL_MOD.recipe_of("x", at), apps[1])
            with self.assertRaisesRegex(ValueError, "no source recipe 'w'"):
                TOOL_MOD.recipe_of("w", at)
        self.assertEqual(TOOL_MOD.recipe_of("simplex-core")["serve"], "app.simplex:5225")

    def test_the_lock_is_said_to_pin_the_run_or_not(self):
        self.assertIn("pinned  yes", TOOL_MOD.locked("x", ROW, {"x": dict(ROW, G="")}))
        for pins in ({"x": dict(ROW, B="cd" * 32)}, {"x": dict(ROW, S="2048")}):
            said = TOOL_MOD.locked("x", ROW, pins)
            self.assertTrue(said.startswith("pinned  no") and "--write-lock" in said, said)
        self.assertIn("pins nothing for x", TOOL_MOD.locked("x", ROW, {}))


if __name__ == "__main__":
    unittest.main()
