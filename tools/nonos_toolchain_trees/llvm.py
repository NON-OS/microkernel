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
"""The llvm bundle: clang and ld.lld with the NONOS sysroot, laid as
userland/nonos_llvm/carry.sh makes it, every path relative to the bin
directory the driver config reads as <CFGDIR>. `cc` is clang by another
name, so the tree holds one clang and a start row names it twice."""

from . import rules

NAME = "llvm"
SYSROOT = "nonos/x86_64/usr"
# What a compile and a static PIE link read (bin/x86_64-nonos-user.cfg of
# userland/nonos_llvm): the two programs, the config, the resource headers,
# the C library and libc++ headers, and each file the config links.
NEEDS = (
    "bin/clang",
    "bin/ld.lld",
    "bin/x86_64-nonos-user.cfg",
    "lib/clang/21/include/stddef.h",
    f"{SYSROOT}/include/stdio.h",
    f"{SYSROOT}/include/c++/v1/iostream",
) + tuple(f"{SYSROOT}/lib/{f}" for f in (
    "crt1.o", "crti.o", "crtn.o", "libc.a", "libc++.a", "libc++abi.a", "libunwind.a",
    "libclang_rt.builtins.a"))


def lay(src, out):
    """The carried layout of `src` (llvm/ of the toolchain userland/nonos_llvm/toolchain.sh makes)
    under `out`, once it holds what a compile and a link read."""
    rules.check(NAME, src, NEEDS)
    rules.copy(src, out)
