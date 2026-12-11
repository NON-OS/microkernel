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
"""A NONOS image small enough to write by hand, for the tests of the probe itself:
one loaded segment that holds the headers, a dynamic section with one
relative relocation, the code and its data. The code writes a message it
finds through the relocated word, makes a call the kernel table does not
hold, and ends its process with a code."""

import struct

BASE, CODE = 0x1000, 0x200
MESSAGE = b"probe: relocated\n"
UNKNOWN = int.from_bytes(b"ZZZZ", "little")


def _mk(tag):
    return int.from_bytes(tag.encode(), "little")


def code(exit_code):
    """The instructions, with the pointer word and message after them."""
    # mov eax, MSOW; mov rdi, [rip+ptr]; mov esi, len; syscall
    # mov eax, ZZZZ; syscall; mov eax, MEXG; mov edi, code; syscall
    head = (b"\xb8" + struct.pack("<I", _mk("MSOW")) + b"\x48\x8b\x3d" + b"\0\0\0\0"
            + b"\xbe" + struct.pack("<I", len(MESSAGE)) + b"\x0f\x05"
            + b"\xb8" + struct.pack("<I", UNKNOWN) + b"\x0f\x05"
            + b"\xb8" + struct.pack("<I", _mk("MEXG")) + b"\xbf" + struct.pack("<I", exit_code)
            + b"\x0f\x05")
    pointer = len(head)
    # The load of the pointer ends 12 bytes into the code.
    head = head[:8] + struct.pack("<i", pointer - 12) + head[12:]
    return head + bytes(8) + MESSAGE, pointer


def build(exit_code=7, machine=62, kind=8, entry=(9, 24)):
    """The bytes of the image; kind is the type of its relocation, 8 for
    relative, and entry one more (tag, value) of its dynamic section."""
    text, pointer = code(exit_code)
    rela_at, dyn_at = 0x100, 0x120
    rela = struct.pack("<QQq", BASE + CODE + pointer, kind, BASE + CODE + pointer + 8)
    dynamic = struct.pack("<QQQQQQQQ", 7, BASE + rela_at, 8, len(rela), *entry, 0, 0)
    size = CODE + len(text)
    header = (b"\x7fELF\x02\x01\x01" + bytes(9)
              + struct.pack("<HHIQQQIHHHHHH", 3, machine, 1, BASE + CODE, 64, 0, 0, 64, 56, 2, 0, 0, 0))
    load = struct.pack("<IIQQQQQQ", 1, 7, 0, BASE, BASE, size, size, 0x1000)
    dyn = struct.pack("<IIQQQQQQ", 2, 6, dyn_at, BASE + dyn_at, BASE + dyn_at, len(dynamic), len(dynamic), 8)
    out = bytearray(size)
    out[:len(header)] = header
    out[64:64 + 112] = load + dyn
    out[rela_at:rela_at + len(rela)] = rela
    out[dyn_at:dyn_at + len(dynamic)] = dynamic
    out[CODE:] = text
    return bytes(out)
