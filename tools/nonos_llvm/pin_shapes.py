# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""More shapes of the shared corpus of pin notes (adr/0008, the tests
page), which pin_corpus.py adds to its own: the file of the shape `one`
with a field of its headers changed. Extended numbering is refused, as no
reader of the kernel or the check walks it: e_phnum PN_XNUM, e_shstrndx
SHN_XINDEX, no e_shnum with a table at e_shoff and its count in section
0, or section 0 not empty. A PT_LOAD with more file bytes than memory is
refused, as the loader of the kernel refuses it."""

import struct

from nonos_llvm import pin_corpus


def changed(data, at, form, value):
    data = bytearray(data)
    struct.pack_into(form, data, at, value)
    return bytes(data)


def more():
    """(name, verdict, bytes) of each shape of this page, all refused."""
    one = pin_corpus.elf([(pin_corpus.note(pin_corpus.desc(pin_corpus.TRAPS[62])), 0)])
    shoff, = struct.unpack_from("<Q", one, 0x28)
    count, = struct.unpack_from("<H", one, 0x3C)
    code = 64 + 56  # the second program header, the PF_X PT_LOAD
    shapes = {"phnum-extended": changed(one, 0x38, "<H", 0xFFFF),
              "shstrndx-extended": changed(one, 0x3E, "<H", 0xFFFF),
              "count-in-section-zero": changed(changed(one, 0x3C, "<H", 0), shoff + 32, "<Q", count),
              "section-zero-not-empty": changed(one, shoff + 32, "<Q", 1),
              "file-past-memory": changed(one, code + 40, "<Q", 15)}
    return [(name, "refuse", data) for name, data in shapes.items()]
