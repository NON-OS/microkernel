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
"""The rust bundle: the sysroot userland/nonos_rustc/carry.sh writes, std of
the triple rustc runs as and of x86_64-nonos-user, its start object and the
target spec rustc finds by name. It holds no program yet: rustc and cargo
run as libraries of rustc-test (userland/nonos_rustc/drive), so `cargo
build` from a bundle waits on the programs being carried."""

from . import rules

NAME = "rust"
HOST = "lib/rustlib/x86_64-unknown-linux-musl/lib"
TARGET = "lib/rustlib/x86_64-nonos-user"
NEEDS = (f"{TARGET}/target.json", f"{TARGET}/lib/nonos_rt.o",
         f"{HOST}/self-contained/rcrt1.o", f"{HOST}/self-contained/libc.a")


def lay(src, out):
    """The sysroot `src` (target/nonos_rustc/rust) under `out`."""
    rules.check(NAME, src, NEEDS)
    rules.copy(src, out)
