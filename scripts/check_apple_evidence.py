#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The boot evidence of the Apple first stage, as a check sees it.

The measurement here is written from the description in
nonos-boot-measure/src/apple_stage.rs, not from its code: SHA-256 under its
domain over the image length and where the relocation table lies, then the
image to __load_end with every relocated slot zero. The stage takes it of
itself while it runs, so the two agreeing holds the stage, the tools and
this file to one definition.

The blocks follow the kernel in the boot object as
nonos-apple-stage1/src/carry_evidence.rs reads them, and the stage hands
each over as a handoff module: the trailer (kind 5) and record (kind 6)
where iBoot loaded them, the measurement (kind 11) from inside the stage.
"""
import hashlib
import struct
from pathlib import Path

DOMAIN = b"NONOS 2026-12 apple stage1 image\0"
R_AARCH64_RELATIVE = 1027
TRAILER, RECORD = b"NONOSBTR", b"NONOSBRR"
KIND_TRAILER, KIND_RECORD, KIND_MEASUREMENT = 5, 6, 11


def measure(raw, rela, load_end):
    """The measurement of the raw stage, `rela` its (start, end) table."""
    image = bytearray(raw[:load_end])
    assert len(image) == load_end, "the raw stage ends before __load_end"
    for at in range(rela[0], rela[1], 24):
        slot, info, _ = struct.unpack_from("<QQq", image, at)
        assert info & 0xFFFF_FFFF == R_AARCH64_RELATIVE and slot % 8 == 0
        image[slot:slot + 8] = bytes(8)
    head = struct.pack("<3Q", load_end, rela[0], rela[1])
    return hashlib.sha256(DOMAIN + head + bytes(image)).digest()


def append(obj, trailer, record):
    """`obj` with the blocks after it; where each payload starts in it."""
    out, at = bytearray(obj), []
    for magic, block in ((TRAILER, trailer), (RECORD, record)):
        out += bytes(-len(out) % 8) + magic + struct.pack("<Q", len(block))
        at.append(len(out))
        out += block
    return bytes(out), at


def check(tmp, load, at, trailer, record, measured):
    """What is wrong with the modules the stage handed over, if anything:
    `load` where the object lay, `at` where each payload began in it."""
    bad = []
    path = Path(tmp) / "stage1-handoff-modules.bin"
    table = path.read_bytes() if path.exists() else b""
    got = {k: (b, s) for b, s, k, _ in struct.iter_unpack("<QQII", table)}
    want = {KIND_TRAILER: (load + at[0], len(trailer)), KIND_RECORD: (load + at[1], len(record))}
    for kind, where in want.items():
        if got.get(kind) != where:
            bad.append(f"module {kind}: handed {got.get(kind)}, carried at {where}")
    if got.get(KIND_MEASUREMENT, (0, 0))[1] != 32:
        bad.append(f"no 32-byte measurement module: {sorted(got)}")
    path = Path(tmp) / "stage1-measurement.bin"
    took = path.read_bytes() if path.exists() else b""
    if took != measured:
        bad.append(f"the stage measured {took.hex() or 'nothing'}, the build {measured.hex()}")
    return bad
