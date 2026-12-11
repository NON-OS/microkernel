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


class OneMuslRule(unittest.TestCase):
    """The C library is built by its one rule (mk/24-nonos-musl.mk) for each
    machine, never again by a capsule; and the Linux guests' compiler is not
    named by a variable that the file of the rule also defines, which make would take
    over the shell and build the guests against the NONOS C library."""

    def test_no_capsule_builds_the_c_library_itself(self):
        for mk in sorted(ROOT.glob("userland/*/Capsule.mk")):
            self.assertNotIn("nonos_musl/build.sh", mk.read_text(), mk.parent.name)
        rule = (ROOT / "mk/24-nonos-musl.mk").read_text()
        self.assertIn("target/nonos_musl-%/nonos-cc:", rule)

    def test_the_guests_compiler_is_not_the_c_librarys_variable(self):
        defined = set(re.findall(r"^(\w+)\s*:?=", (ROOT / "mk/24-nonos-musl.mk").read_text(), re.M))
        guests = (ROOT / "userland/linux_guests/Guests.mk").read_text()
        used = set(re.findall(r"\$\((NONOS_\w+)\)", guests))
        self.assertFalse(defined & used, defined & used)


class LinuxGuestCompiler(unittest.TestCase):
    """The dev shell holds no musl-gcc: every guest rule calls MUSL_CC, which
    the shell names, and the loader the guests ask for is the one the ldmusl
    guest serves."""

    GUESTS = ROOT / "userland/linux_guests"

    def test_no_guest_rule_calls_musl_gcc_by_name(self):
        for mk in sorted(self.GUESTS.glob("*.mk")):
            for n, line in enumerate(mk.read_text().splitlines(), 1):
                if line.startswith("\t") or line.lstrip().startswith(("@", "$(MUSL_CC)")):
                    self.assertNotIn("musl-gcc ", line, f"{mk.name}:{n}")

    def test_the_dev_shell_names_the_compiler_and_the_library(self):
        shell = (ROOT / "tools/nix/shell.nix").read_text()
        self.assertIn("NONOS_LINUX_MUSL_CC =", shell)
        self.assertIn("NONOS_LINUX_MUSL_LIBC =", shell)
        guests = (self.GUESTS / "Guests.mk").read_text()
        self.assertIn("MUSL_CC := $(or $(NONOS_LINUX_MUSL_CC),musl-gcc)", guests)

    def test_the_shared_guest_names_itself_so_a_program_finds_it_in_lib(self):
        # Without a soname a linker may record the build path of the library, which
        # the /lib of the guest never holds.
        guests = (self.GUESTS / "Guests.mk").read_text()
        rule = next(l for l in guests.splitlines() if "-shared" in l)
        self.assertIn("-Wl,-soname,libprobe.so", rule)


if __name__ == "__main__":
    unittest.main()
