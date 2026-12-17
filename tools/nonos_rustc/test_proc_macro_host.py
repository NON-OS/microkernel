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

"""The host of the recipe is static, and a static host can load no proc
macro. Bootstrap asked whether the host target makes one before it added
crt-static, so stage 2 built proc macros for it and failed on
darling_macro; patch 0003 builds them for the build machine alone."""

import tomllib
import unittest
from pathlib import Path

from nonos_rustc import bootstrap, pins

PATCHES = Path(__file__).resolve().parents[2] / "userland/nonos_rustc/patches"


class ProcMacroHost(unittest.TestCase):
    def test_the_host_is_static(self):
        doc = tomllib.loads(bootstrap.text("/m", "/c", "/b/ar", "/b/ranlib", 2, "/n", ("llvm-config",)))
        self.assertIs(doc["target"][pins.HOST]["crt-static"], True)

    def test_a_static_target_takes_no_dual_proc_macros(self):
        added = [line for p in sorted(PATCHES.glob("*.patch")) for line in p.read_text().splitlines()]
        self.assertIn("+                    if !not_supported && self.crt_static(target) != Some(true) {", added)


if __name__ == "__main__":
    unittest.main()
