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
"""The size of each stripped program against the image bound of the kernel,
ELF_MAX of src/syscall/microkernel/capsule_load/bounds.rs, read from that
file so the two cannot drift: a program over it is not loaded by any call
that takes an image (adr/0004-spawn-image-staged-in-frames.md)."""

import re
from pathlib import Path

BOUNDS = "src/syscall/microkernel/capsule_load/bounds.rs"
CONST = re.compile(r"pub\(crate\) const ELF_MAX: usize = ([0-9 *]+);")


def elf_max(root):
    """ELF_MAX in bytes, as bounds.rs under `root` writes it (a product of
    integers)."""
    m = CONST.search((Path(root) / BOUNDS).read_text())
    if not m:
        raise SystemExit(f"{BOUNDS}: no ELF_MAX of the expected form")
    n = 1
    for part in m.group(1).split("*"):
        n *= int(part)
    return n


def lines(sizes, limit):
    """One line per (name, bytes), saying whether it is over `limit`, and
    whether any was."""
    out, over = [], False
    for name, n in sizes:
        if n > limit:
            over = True
            out.append(f"{name} {n} bytes stripped, {n - limit} over the {limit} of ELF_MAX")
        else:
            out.append(f"{name} {n} bytes stripped, within the {limit} of ELF_MAX")
    return out, over
