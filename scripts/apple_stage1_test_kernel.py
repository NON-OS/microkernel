#!/usr/bin/env python3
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

"""Test kernels for the Apple stage's QEMU check, enrolled, signed and
attested there with throwaway keys and carried, so the stage's checks and
its entry run on real images without building the NONOS kernel. Each file is
the same every time, so its enrollment is the only fresh part.

    apple_stage1_test_kernel.py <out.elf>            # ET_EXEC, `wfe; b .`
    apple_stage1_test_kernel.py --entered <out.elf>  # what the stage enters

The default is the smallest AArch64 ELF the signing chain takes: one
segment holding `wfe; b .`, linked at a fixed address. It is not an image
the loader places (an ET_EXEC with no arm64 Image header), so the stage
must refuse it after admitting it.

--entered is a kernel as the loader places one: a self-relocating ET_DYN
linked low, an arm64 Image header at its entry (text_offset 0x80000, its
image_size past its BSS), a read-execute segment and a read-write one with
a BSS. Written only with PC-relative addressing, it runs wherever it is
put. On entry it records x0 to x3, CurrentEL, SCTLR_EL2, its own entry
address, the first word at x0, the OR of every BSS word and a word of its
data, writes them over semihosting to stage1-entered.bin and exits with
ENTERED_EXIT.
"""

import struct
import sys

LOAD = 0x4008_0000
OFFSET = 0x1000
# wfe; b .
CODE = struct.pack("<II", 0xD503205F, 0x17FFFFFF)


def elf():
    header = struct.pack(
        "<4sBBBBB7sHHIQQQIHHHHHH",
        b"\x7fELF", 2, 1, 1, 0, 0, bytes(7),  # 64-bit, little endian, SysV
        2, 0xB7, 1,                           # executable, AArch64, version 1
        LOAD, 64, 0,                          # entry, program headers, no sections
        0, 64, 56, 1, 64, 0, 0,
    )
    load = struct.pack("<IIQQQQQQ", 1, 5, OFFSET, LOAD, LOAD, len(CODE), len(CODE), OFFSET)
    image = header + load
    return image + bytes(OFFSET - len(image)) + CODE


# --entered: the layout, and what the record holds.
ENTERED_EXIT = 0x5E
TEXT = 0x8_0000            # the image's link address and text_offset
DATA = TEXT + 0x1000       # the read-write segment
BSS_LEN = 0x1000
STACK_ROOM = 0x4000        # image_size's room past the BSS, as start.S has
DATA_FILE = 0x100          # the read-write segment's file bytes
KNOWN = 0x0123_4567_89AB_CDEF
RECORD_MAGIC = b"NONOSENT"
# The record's u64 fields, in order, at the data segment's start.
FIELDS = ("magic", "x0", "x1", "x2", "x3", "el", "sctlr", "pc", "fdt", "bss", "known")
REC = 0x00
REC_LEN = 8 * len(FIELDS)
OPEN_BLK, WRITE_BLK, EXIT_BLK, NAME = 0x60, 0x80, 0xA0, 0xC0
NAME_TEXT = b"stage1-entered.bin\0"


def _adr(rd, pc, target):
    off = target - pc
    assert -(1 << 20) <= off < (1 << 20)
    return 0x10000000 | (off & 3) << 29 | ((off >> 2) & 0x7FFFF) << 5 | rd


def _str(rt, rn, imm):
    return 0xF9000000 | (imm // 8) << 10 | rn << 5 | rt


def _ldr_post(rt, rn, imm):
    return 0xF8400400 | (imm & 0x1FF) << 12 | rn << 5 | rt


def _mov(rd, rm):
    return 0xAA0003E0 | rm << 16 | rd


def _movz(rd, imm):
    return 0xD2800000 | imm << 5 | rd


def _add(rd, rn, imm):
    return 0x91000000 | imm << 10 | rn << 5 | rd


HLT_SEMIHOST = 0xD45E0000


def _code(base):
    """The entered kernel's instructions, starting at `base` (its entry)."""
    w = []

    def at():
        return base + 4 * len(w)
    # The arm64 Image header: code0 branches past it.
    header_words = 16
    w.append(0x14000000 | header_words)              # b .+64
    w += [0] * (header_words - 1)                    # filled in by `image`
    off = {f: REC + 8 * i for i, f in enumerate(FIELDS)}
    w += [_mov(19, 0), _mov(20, 1), _mov(21, 2), _mov(22, 3)]
    w.append(_adr(9, at(), DATA))
    for f, r in (("x0", 19), ("x1", 20), ("x2", 21), ("x3", 22)):
        w.append(_str(r, 9, off[f]))
    w += [0xD538424A, _str(10, 9, off["el"])]        # mrs x10, CurrentEL
    w += [0xD53C100A, _str(10, 9, off["sctlr"])]     # mrs x10, SCTLR_EL2
    w.append(_adr(10, at(), base))
    w.append(_str(10, 9, off["pc"]))
    w.append(0xB940026A)                             # ldr w10, [x19]
    w.append(_str(10, 9, off["fdt"]))
    w.append(_adr(11, at(), DATA + DATA_FILE))
    w += [_movz(12, BSS_LEN // 8), _movz(13, 0)]
    loop = at()
    w.append(_ldr_post(14, 11, 8))
    w.append(0xAA0E01AD)                             # orr x13, x13, x14
    w.append(0xF100058C)                             # subs x12, x12, #1
    w.append(0x54000001 | (((loop - at()) // 4) & 0x7FFFF) << 5)  # b.ne loop
    w.append(_str(13, 9, off["bss"]))
    # SYS_OPEN(name, "wb", len), then SYS_WRITE(handle, record, len),
    # SYS_CLOSE(handle), SYS_EXIT(ADP_Stopped_ApplicationExit, code).
    w.append(_adr(10, at(), DATA + NAME))
    w.append(_str(10, 9, OPEN_BLK))
    w += [_movz(0, 0x01), _add(1, 9, OPEN_BLK), HLT_SEMIHOST]
    w.append(_str(0, 9, WRITE_BLK))
    w.append(_adr(10, at(), DATA + REC))
    w.append(_str(10, 9, WRITE_BLK + 8))
    w += [_movz(0, 0x05), _add(1, 9, WRITE_BLK), HLT_SEMIHOST]
    w += [_movz(0, 0x02), _add(1, 9, WRITE_BLK), HLT_SEMIHOST]
    w += [_movz(0, 0x18), _add(1, 9, EXIT_BLK), HLT_SEMIHOST]
    w.append(0x14000000)                             # b .
    return w


def _data():
    d = bytearray(DATA_FILE)
    d[REC:REC + 8] = RECORD_MAGIC
    struct.pack_into("<Q", d, REC + 8 * FIELDS.index("known"), KNOWN)
    struct.pack_into("<QQ", d, OPEN_BLK + 8, 5, len(NAME_TEXT) - 1)       # mode "wb", length
    struct.pack_into("<Q", d, WRITE_BLK + 16, REC_LEN)
    struct.pack_into("<QQ", d, EXIT_BLK, 0x2_0026, ENTERED_EXIT)
    d[NAME:NAME + len(NAME_TEXT)] = NAME_TEXT
    return bytes(d)


def entered():
    words = _code(TEXT)
    text = bytearray(b"".join(struct.pack("<I", x) for x in words))
    image_size = DATA + DATA_FILE + BSS_LEN + STACK_ROOM - TEXT
    struct.pack_into("<QQQ", text, 8, TEXT, image_size, 0xA)  # text_offset, image_size, flags
    text[56:60] = b"ARM\x64"
    data = _data()
    text_off, data_off = 0x1_0000, 0x1_1000
    header = struct.pack(
        "<4sBBBBB7sHHIQQQIHHHHHH",
        b"\x7fELF", 2, 1, 1, 0, 0, bytes(7),
        3, 0xB7, 1,                           # ET_DYN, AArch64, version 1
        TEXT, 64, 0,
        0, 64, 56, 2, 64, 0, 0,
    )
    rx = struct.pack("<IIQQQQQQ", 1, 5, text_off, TEXT, 0, len(text), len(text), 0x1000)
    rw = struct.pack("<IIQQQQQQ", 1, 6, data_off, DATA, 0, len(data), len(data) + BSS_LEN, 0x1000)
    out = bytearray(header + rx + rw)
    out += bytes(text_off - len(out)) + text
    out += bytes(data_off - len(out)) + data
    return bytes(out)


if __name__ == "__main__":
    args = sys.argv[1:]
    if args[:1] == ["--entered"] and len(args) == 2:
        image = entered()
    elif len(args) == 1:
        image = elf()
    else:
        sys.exit(__doc__)
    with open(args[-1], "wb") as f:
        f.write(image)
