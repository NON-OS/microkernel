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
"""CRuby links json, whose SIMD probe needs __cpu_model of compiler-rt;
the NONOS builtins archive has none, so build.sh builds json without it."""

import os
import re
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def read(*parts):
    with open(os.path.join(ROOT, *parts)) as f:
        return f.read()


class JsonWithoutCpuModel(unittest.TestCase):

    def test_builtins_have_no_cpu_model(self):
        # The recipe linuxBuiltins (tools/nix/capsules.nix) runs.
        nix = read("tools", "nix", "capsules.nix")
        block = nix[nix.index("linuxBuiltins = "):]
        self.assertIn("tools/nonos_builtins/build.sh", block[: block.index("'';")])
        script = read("tools", "nonos_builtins", "build.sh")
        self.assertIn("x86_64) lists='GENERIC_SOURCES|x86_80_BIT_SOURCES' ;;", script)
        self.assertNotIn("x86_ARCH_SOURCES", script)
        self.assertNotIn("cpu_model", script)

    def test_json_is_built_without_simd(self):
        build = read("userland", "nonos_ruby", "build.sh")
        self.assertIn("json", read("userland", "nonos_ruby", "ext.list").split())
        export = build.index("\nexport JSON_DISABLE_SIMD=1\n")
        self.assertLess(export, build.rindex('"$SRC/configure"'))
        self.assertLess(export, build.rindex("step make.log make"))
        self.assertIsNone(re.search(r"(?m)^\s*unset JSON_DISABLE_SIMD", build))


if __name__ == "__main__":
    unittest.main()
