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
"""The lean LLVM: the tool set read from the source, each tool but
llvm-config off, the fixed set of switches off."""

import tempfile
import unittest
from pathlib import Path

from nonos_rustc import lean


def tree(root, names, bare=()):
    """A Rust source under `root` whose LLVM tools directory holds `names`,
    each with a CMakeLists.txt, and `bare`, directories without one."""
    tools = Path(root) / "src" / "llvm-project" / "llvm" / "tools"
    for n in names:
        (tools / n).mkdir(parents=True)
        (tools / n / "CMakeLists.txt").write_text("")
    for n in bare:
        (tools / n).mkdir(parents=True)
    (tools / "CMakeLists.txt").write_text("")
    return root


class Lean(unittest.TestCase):
    def test_a_tool_key_is_spelled_as_cmake_spells_it(self):
        self.assertEqual(lean.tool_key("remarks-shlib"), "LLVM_TOOL_REMARKS_SHLIB_BUILD")
        self.assertEqual(lean.tool_key("lto"), "LLVM_TOOL_LTO_BUILD")

    def test_the_tools_are_the_directories_with_a_cmake_list(self):
        with tempfile.TemporaryDirectory() as d:
            src = tree(d, ["lto", "llvm-config", "gold"], bare=["xcode-toolchain"])
            self.assertEqual(lean.tools(src), ["gold", "llvm-config", "lto"])

    def test_a_source_without_llvm_config_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            with self.assertRaises(SystemExit):
                lean.tools(tree(d, ["lto"]))

    def test_every_tool_but_llvm_config_is_off(self):
        got = lean.keys(["llvm-config", "lto", "remarks-shlib", "lto"])
        self.assertEqual(got[len(lean.OFF):], ["LLVM_TOOL_LTO_BUILD", "LLVM_TOOL_REMARKS_SHLIB_BUILD"])
        self.assertNotIn("LLVM_TOOL_LLVM_CONFIG_BUILD", got)

    def test_the_fixed_set_leaves_the_tools_and_utils_the_bootstrap_installs(self):
        for key in ("LLVM_INCLUDE_TOOLS", "LLVM_BUILD_TOOLS", "LLVM_BUILD_UTILS"):
            self.assertNotIn(key, lean.OFF)
        self.assertIn("LLVM_INCLUDE_UTILS", lean.OFF)
        self.assertIn("LLVM_BUILD_LLVM_DYLIB", lean.OFF)


if __name__ == "__main__":
    unittest.main()
