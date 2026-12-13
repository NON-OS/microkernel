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
"""The recipes of the heavy development tools as a Nix build runs them: no
assignment over a compiler variable the build environment exports, the host
C compiler a Nix build can link with, the object merge of GHC named by
path, no read of a file a later build step writes, and no unpacked script
started by its own first line, which names /usr/bin/env, absent in a Nix
build."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def read(rel):
    return (ROOT / rel).read_text()


class HeavyRecipes(unittest.TestCase):
    def test_rustc_scripts_leave_cc_and_cxx_alone(self):
        # stdenv exports CC and CXX; an assignment changes what LLVM, built by
        # the Rust bootstrap under the script, takes as its compiler.
        for rel in ("userland/nonos_rustc/build.sh", "userland/nonos_rustc/test/std_proof.sh"):
            self.assertIsNone(re.search(r'(?m)(^|[\s;])(CC|CXX)=', read(rel)), rel)

    def test_haskell_host_compiler_is_the_wrapped_clang_in_nix(self):
        self.assertIn("NONOS_HOST_CC=${pins.llvm.clang}/bin/clang", read("tools/nix/haskell-test.nix"))
        prep = read("userland/nonos_haskell/prepare.sh")
        self.assertIn('HOST_CC="${NONOS_HOST_CC:-$(tool clang)}"', prep)
        self.assertIn('configure --prefix="$BOOT/unused" CC="$HOST_CC"', prep)
        self.assertIn('CC_STAGE0="$HOST_CC"', prep)

    def test_haskell_merges_objects_with_gnu_ld_named_by_path(self):
        # ld.lld 21 -r writes section symbols on SHN_UNDEF, and the ld first
        # on PATH differs between a Nix build and one outside it.
        nix = read("tools/nix/haskell-test.nix")
        self.assertIn("NONOS_MERGE_LD=${pkgs.binutils-unwrapped}/bin/ld.bfd", nix)
        prep = read("userland/nonos_haskell/prepare.sh")
        self.assertIn('MERGE="${NONOS_MERGE_LD:-$(tool ld.bfd)}"', prep)
        self.assertIn('MergeObjsCmd="$MERGE"', prep)
        self.assertIn('"GNU ld"*) ;;', prep)
        build = read("userland/nonos_haskell/build.sh")
        self.assertIn('bash "$HERE/sections.sh" "${objs[@]}"', build)

    def test_haskell_reads_the_ghc_internal_version_from_configure(self):
        build = read("userland/nonos_haskell/build.sh")
        self.assertNotIn("ghc-internal/ghc-internal.cabal\"", build)
        self.assertIn('"$B/hadrian/cfg/system.config"', build)

    def test_kotlinc_runs_under_bash_not_its_first_line(self):
        build = read("userland/nonos_kotlin/build.sh")
        self.assertIn('bash "$KOTLINC/bin/kotlinc"', build)
        self.assertIsNone(re.search(r'(?m)^[^#]*[^h] "\$KOTLINC/bin/kotlinc"', build))


if __name__ == "__main__":
    unittest.main()
