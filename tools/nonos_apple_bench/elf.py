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
"""The load segments of an aarch64 ELF, and the patch of its code."""

import struct

from . import sysreg

PT_LOAD, PF_X = 1, 1
AARCH64 = 183


def loads(image):
    """(flags, file offset, address, file size) of each load segment."""
    if image[:6] != b"\x7fELF\x02\x01" or struct.unpack_from("<H", image, 18)[0] != AARCH64:
        raise ValueError("not an aarch64 ELF")
    table = struct.unpack_from("<Q", image, 0x20)[0]
    size, count = struct.unpack_from("<HH", image, 0x36)
    out = []
    for i in range(count):
        kind, flags, offset, address, _, length = struct.unpack_from("<IIQQQQ", image, table + i * size)
        if kind == PT_LOAD:
            out.append((flags, offset, address, length))
    return out


def link_base(image):
    """The lowest address the ELF is linked at."""
    return min(address for _, _, address, _ in loads(image))


def patch(image):
    """sysreg.patch over the code of the ELF."""
    code = [(at, at + size) for flags, at, _, size in loads(image) if flags & PF_X and size]
    return sysreg.patch(image, code)
