#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The boot evidence and trackpad firmware the Apple first stage carries, as
a check sees them.

The measurement here is written from the description in
nonos-boot-measure/src/apple_stage.rs, not from its code: SHA-256 under its
domain over the image length and where the relocation table lies, then the
image to __load_end with every relocated slot zero. The stage takes it of
itself while it runs, so the two agreeing holds the stage, the tools and
this file to one definition.

The blocks follow the kernel in the boot object as
nonos-apple-stage1/src/carry_evidence.rs and carry_firmware.rs read them,
and the stage hands each over as a handoff module: the trailer (kind 5), the
record (kind 6), the firmware manifest (kind 13) and the trackpad file (kind
14) as copies clear of the stage and the placed kernel, which may lie over
what iBoot loaded, and the measurement (kind 11) from inside the stage.
"""
import hashlib
import struct
from pathlib import Path

DOMAIN = b"NONOS 2026-12 apple stage1 image\0"
R_AARCH64_RELATIVE = 1027
# The magic and the module kind of each block, in the order they are carried.
BLOCKS = ((b"NONOSBTR", 5), (b"NONOSBRR", 6), (b"NONOSFWM", 13), (b"NONOSFWT", 14))
KIND_MEASUREMENT = 11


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


def append(obj, carried):
    """`obj` with the bytes `carried` after it, one for each of BLOCKS."""
    out = bytearray(obj)
    for (magic, _), block in zip(BLOCKS, carried, strict=True):
        out += bytes(-len(out) % 8) + magic + struct.pack("<Q", len(block))
        out += block
    return bytes(out)


def check(tmp, ram_base, in_use, carried, measured):
    """What is wrong with the modules the stage handed over, if anything:
    each must hold the bytes carried, read back from the RAM of the guest,
    and touch no (start, end) of `in_use`, the stage and the placed kernel."""
    bad = []
    path = Path(tmp) / "stage1-handoff-modules.bin"
    table = path.read_bytes() if path.exists() else b""
    got = {k: (b, s) for b, s, k, _ in struct.iter_unpack("<QQII", table)}
    for (_, kind), block in zip(BLOCKS, carried, strict=True):
        base, size = got.get(kind, (0, 0))
        if size != len(block) or base < ram_base:
            bad.append(f"module {kind}: handed {size} bytes at {base:#x}, carried {len(block)}")
            continue
        if any(s < base + size and base < e for s, e in in_use):
            bad.append(f"module {kind} at {base:#x} lies in the stage or the placed kernel")
        with open(Path(tmp) / "ram.img", "rb") as f:
            f.seek(base - ram_base)
            if f.read(size) != block:
                bad.append(f"module {kind} at {base:#x} does not hold the bytes carried")
    if got.get(KIND_MEASUREMENT, (0, 0))[1] != 32:
        bad.append(f"no 32-byte measurement module: {sorted(got)}")
    path = Path(tmp) / "stage1-measurement.bin"
    took = path.read_bytes() if path.exists() else b""
    if took != measured:
        bad.append(f"the stage measured {took.hex() or 'nothing'}, the build {measured.hex()}")
    return bad
