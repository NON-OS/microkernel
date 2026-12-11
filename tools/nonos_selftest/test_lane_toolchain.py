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

"""What the selftest make lanes need from the dev shell. `make selftest`
runs inside `nix develop`, whose environment is not the nix derivations':
it exports CC=gcc, and holds only the tools the shell lists of the flake. Two
lanes never booted on a KVM host for that. These tests read the build
scripts and the definition of the shell, so each fails on the tree that broke."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent


class MuslCompiler(unittest.TestCase):
    def test_the_c_library_is_built_by_clang_whatever_the_shell_sets_cc_to(self):
        # Its flags are clang (--target, -fuse-ld=lld); `nix develop`
        # exports CC=gcc, which took the place of the default.
        script = (ROOT / "userland/nonos_musl/build.sh").read_text()
        self.assertIsNone(re.search(r"\$\{CC[:}-]", script), "build.sh reads the shell's CC")
        self.assertIn('CC="${MUSL_CC:-clang}"', script)


if __name__ == "__main__":
    unittest.main()
