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


"""Seed ax88179_rx with transfers framed as the chip frames them (the
layout rx_header.rs gives): frames behind a 2-byte pad, each padded to 8
bytes, a table of 32-bit entries, then the trailer with the entry count
and the offset of the table. Each input is the flags byte, the 16-bit size of
the buffer of the caller, then the transfer."""

import argparse
import pathlib
import struct

CRC_ERROR = 1 << 29
DROPPED = 1 << 31


def transfer(frames, marks=None):
    """`frames` is the length of each frame without its pad, 0 for a filler
    entry; `marks` the flag bits of each table entry."""
    marks = marks or [0] * len(frames)
    body, table = bytearray(), bytearray()
    for n, (length, mark) in enumerate(zip(frames, marks)):
        if length == 0:
            table += struct.pack("<I", mark)
            continue
        body += bytes(2) + bytes((n * 31 + i) & 0xFF for i in range(length))
        body += bytes(-len(body) % 8)
        table += struct.pack("<I", (length + 2) << 16 | mark)
    at = len(body)
    return bytes(body + table + struct.pack("<I", len(frames) | at << 16))


SEEDS = {
    "one": transfer([60]),
    "three": transfer([60, 1514, 98]),
    "marked": transfer([60, 64, 64], [0, CRC_ERROR, DROPPED]),
    "filler": transfer([0, 60]),
    "runt_and_long": transfer([12, 1516, 60]),
}


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", required=True, help="corpus/ax88179_rx")
    out = pathlib.Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    for name, raw in SEEDS.items():
        (out / name).write_bytes(bytes([0]) + struct.pack("<H", 1514) + raw)
    print(f"wrote {len(SEEDS)} seeds to {out}")


if __name__ == "__main__":
    main()
