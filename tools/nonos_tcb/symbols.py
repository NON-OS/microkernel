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
"""Machine code of a linked kernel by function, from `nm -S -C`, and where
each function came from.

A function is placed in the source file of the first line-table row at its
start address: the prologue belongs to the function itself, never to code
inlined into it, so that file is where the function is written. Its crate
comes from the demangled path. A generic function instantiated for a
kernel type is written in the crate that defines it, so a `Vec` method
counts under `alloc` whatever it holds."""

import bisect
import re

CODE_TYPES = frozenset("tTwW")
LEADING = re.compile(r"^(?:<(?:impl )?)?(?:&(?:mut )?)?(?:dyn )?")
CRATE = re.compile(r"([A-Za-z_][A-Za-z0-9_]*)::")
NO_CRATE = "(c or asm)"


def functions(nm_text):
    """[(address, size, name)] for every sized code symbol."""
    out = []
    for line in nm_text.splitlines():
        parts = line.split(" ", 3)
        if len(parts) < 4 or parts[2] not in CODE_TYPES:
            continue
        try:
            address, size = int(parts[0], 16), int(parts[1], 16)
        except ValueError:
            continue
        if size:
            out.append((address, size, parts[3]))
    return out


def crate_of(name):
    """The crate a demangled Rust path starts with; C and assembly symbols
    have no path and share one bucket."""
    m = CRATE.match(LEADING.sub("", name, count=1))
    return m.group(1) if m else NO_CRATE


class Placer:
    """Finds the source file of the code at an address."""

    def __init__(self, row_list):
        ordered = sorted((a, p) for a, p, _ in row_list)
        self.addresses = [a for a, _ in ordered]
        self.paths = [p for _, p in ordered]

    def file_of(self, address, size):
        i = bisect.bisect_left(self.addresses, address)
        if i < len(self.addresses) and self.addresses[i] < address + size:
            return self.paths[i]
        return None


def bytes_by(funcs, key):
    """{key(function): total bytes}."""
    out = {}
    for f in funcs:
        k = key(f)
        out[k] = out.get(k, 0) + f[1]
    return out
