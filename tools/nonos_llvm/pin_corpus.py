# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The shared corpus of pin note shapes (adr/0008, the tests page): small ELF files, each with
the verdict every reader of a pin note must give it (pins of tools/nonos-native-check, the host
model of the kernel, the seal test), more in pin_shapes.py. CORPUS holds `NAME VERDICT BYTES` a
line, BYTES chunks joined by +, hex pairs or N*HH, written by `python3 -m nonos_llvm.pin_corpus`.
The file: a PT_LOAD R of the headers; 16 bytes of code at 0x100 in a PF_X PT_LOAD at 0x1100,
0x100 bytes of bss after it; 16 bytes of data, trap bytes included, at 0x110 in a PF_R|PF_W
PT_LOAD at 0x2110; the section headers; the notes. x86_64 code traps at 0x1101 and 0x110e (its
last two bytes), aarch64 code at 0x1104, with svc #0 bytes at 0x110a, off the words."""

import itertools
import struct
from pathlib import Path

from nonos_llvm import pin_shapes

CORPUS = Path(__file__).resolve().parents[2] / "userland/kernel_proofs/corpus/trap_pin_notes.txt"
PINS = 0x534E4950
CODE = {62: bytes([0x90, 0x0F, 0x05, 0xC3]) + b"\x90" * 10 + b"\x0f\x05",
        183: struct.pack("<4I", 0xD503201F, 0xD4000001, 0x00010000, 0xD65FD400)}
TRAPS = {62: [0x1101, 0x110E], 183: [0x1104]}
HEAD = """# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
# The pin note shapes of adr/0008 (the tests page), one a line: NAME VERDICT BYTES, the whole
# ELF file, BYTES chunks joined by +, each hex pairs or N*HH. Written by
# tools/nonos_llvm/pin_corpus.py; read by tools/nonos-native-check and the readers of the kernel.
"""


def note(desc, owner=b"NONOS\0", kind=PINS, g=4):
    """A note laid out to the alignment g of its section."""
    pad = lambda b, at: b + b"\0" * (-(at + len(b)) % g)
    return struct.pack("<III", len(owner), len(desc), kind) + pad(owner, 12) + pad(desc, 0)


def desc(pins, machine=62, version=1, count=None):
    return struct.pack("<BBHI", version, 0, machine, len(pins) if count is None else count) + \
        b"".join(struct.pack("<Q", p) for p in pins)


def elf(sections, machine=62, kind=3, shnum=None, shentsize=64, extra=0, code=None, data=b"\x90\x90\x0f\x05",
        first=(4, 0)):
    """The file, `sections` a list of (bytes, flags[, align]) notes in turn;
    extra adds to the size of the last note section as its header gives
    it; code and data, the first bytes of the data, and first, the flags
    and address of the first PT_LOAD, in place of those above."""
    code = code or CODE[machine]
    body = bytearray(0x100) + code + data + b"\0" * (16 - len(data))
    shoff, end = len(body), 0x100 + len(code)
    headers, at = [b"\0" * 64], shoff + 64 * (len(sections) + 1)
    for i, (blob, flags, *g) in enumerate(sections):
        size = len(blob) + (extra if i == len(sections) - 1 else 0)
        headers.append(struct.pack("<IIQQQQIIQQ", 0, 7, flags, 0, at, size, 0, 0, (g or [4])[0], 0))
        at += len(blob)
    phdrs = [(1, first[0], 0, first[1], 0x100, 0x100), (1, 5, 0x100, 0x1100, len(code), len(code) + 0x100),
             (1, 6, end, 0x2000 + end, 16, 16)]
    phbytes = b"".join(struct.pack("<IIQQQQQQ", t, f, o, v, v, fs, ms, 0x10) for t, f, o, v, fs, ms in phdrs)
    head = b"\x7fELF" + bytes([2, 1, 1]) + b"\0" * 9 + struct.pack(
        "<HHIQQQIHHHHHH", kind, machine, 1, 0x1100, 64, shoff, 0, 64, 56, len(phdrs), shentsize,
        len(headers) if shnum is None else shnum, 0)
    body[0:64 + len(phbytes)] = head + phbytes
    return bytes(body) + b"".join(headers) + b"".join(blob for blob, *_ in sections)


def shapes():
    """(name, verdict, bytes) of every shape the tests page names."""
    one = lambda pins, machine=62: elf([(note(desc(pins, machine)), 0)], machine)
    base = lambda **kw: elf([(note(desc(TRAPS[62])), 0)], **kw)
    owned = lambda *a, **kw: elf([(note(desc(TRAPS[62]), *a, **kw), 0)])
    owned_desc = lambda **kw: elf([(note(desc(TRAPS[62], **kw)), 0)])
    take = {"one": one(TRAPS[62]), "one-aarch64": one(TRAPS[183], 183), "last-whole-trap": one([0x110E]),
            "beside-another-owner": elf([(note(b"\1\2\3\4", b"GNU\0", 3) + note(desc(TRAPS[62])), 0)]),
            "beside-a-section-aligned-to-8": elf([(note(bytes(range(16)), b"GNU\0", 5, 8) * 2, 0, 8),
                                                  (note(desc(TRAPS[62])), 0)])}
    refuse = {
        "none": elf([]), "two": elf([(note(desc(TRAPS[62])) * 2, 0)]),
        "two-sections": elf([(note(desc(TRAPS[62])), 0)] * 2), "another-owner": owned(b"NONOX\0"),
        "another-type": owned(kind=PINS + 1), "in-a-section-aligned-to-8": elf([(note(desc(TRAPS[62]), g=8), 0, 8)]),
        "owner-of-5": owned(b"NONOS"), "owner-of-7": owned(b"NONOS\0\0"), "owner-of-8": owned(b"NONOS\0\0\0"),
        "beside-an-owner-of-7": elf([(note(desc(TRAPS[62]), b"NONOS\0\0") + note(desc(TRAPS[62])), 0)]),
        "beside-a-section-aligned-to-16": elf([(note(b"\1\2\3\4", b"GNU\0", 3, 16), 0, 16), (note(desc(TRAPS[62])), 0)]),
        "another-machine": elf([(note(desc(TRAPS[62], 183)), 0)]), "another-version": owned_desc(version=2),
        "count-past-max": elf([(note(desc([0] * 4097)), 0)]), "count-under-the-size": owned_desc(count=1),
        "count-past-the-size": owned_desc(count=3), "size-past-section": base(extra=-8),
        "section-past-file": base(extra=4096), "shnum-wraps": base(shnum=0xFFFF), "empty-table": one([]),
        "shentsize-wraps": base(shentsize=0xFFFF), "not-position-independent": base(kind=2),
        "loads-share-a-page": base(first=(4, 0x1000)), "runs-within-a-page": base(first=(5, 0)),
        "not-ascending": one(TRAPS[62][::-1]), "repeated": one([0x1101, 0x1101]), "in-data": one([0x1101, 0x2112]),
        "in-bss": one([0x1101, 0x1112]), "not-a-trap": one([0x1103]), "aarch64-not-aligned": one([0x110A], 183),
        "one-byte-past": elf([(note(desc([0x110F])), 0)], code=CODE[62][:15] + b"\x0f", data=b"\x05"),
        "aarch64-not-a-trap": one([0x1100], 183), "aarch64-past": one([0x1110], 183)}
    return [(n, "take", b) for n, b in take.items()] + [(n, "refuse", b) for n, b in refuse.items()] + \
        pin_shapes.more()


def encode(data):
    """BYTES of data: a run of 16 or more of one byte as N*HH."""
    chunks, plain = [], b""
    for value, run in itertools.groupby(data):
        run = bytes(run)
        if len(run) < 16:
            plain += run
            continue
        chunks, plain = chunks + ([plain.hex()] if plain else []) + [f"{len(run)}*{value:02x}"], b""
    return "+".join(chunks + ([plain.hex()] if plain else []))


def read(path=CORPUS):
    """[(name, verdict, bytes)] of the corpus file."""
    decode = lambda text: b"".join(bytes([int(c[-2:], 16)]) * int(c[:-3]) if "*" in c else bytes.fromhex(c)
                                   for c in text.split("+"))
    lines = [line.split() for line in path.read_text().splitlines() if line and not line.startswith("#")]
    return [(name, verdict, decode(blob)) for name, verdict, blob in lines]


def text():
    """The corpus file of the shapes."""
    return HEAD + "".join(f"{n} {v} {encode(b)}\n" for n, v, b in shapes())


if __name__ == "__main__":
    CORPUS.write_text(text())
