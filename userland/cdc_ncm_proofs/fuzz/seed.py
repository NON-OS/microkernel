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


"""Seed cdc_ncm_ntb with well-formed blocks laid out as USB NCM 1.0
section 3 gives them: NTB16 and NTB32, one and two NDPs, a CRC NDP passed
over, and a datagram too long for the buffer of the caller. Each input is the
format byte, the 16-bit size word, then the block."""

import argparse
import pathlib
import struct

# (NTH signature, header length, NDP signature, CRC NDP signature,
#  NDP fixed part, offset of its next index, field format)
NTB16 = (b"NCMH", 12, b"NCM0", b"NCM1", 8, 6, "<H")
NTB32 = (b"ncmh", 16, b"ncm0", b"ncm1", 16, 8, "<I")


def block(fmt, length, ndps):
    """`ndps` is [(at, crc, next, [(index, len)])]; datagram bytes count up."""
    sign, hlen, ndp, crc, fixed, nxt, w = fmt
    b = bytearray(i & 0xFF for i in range(length))
    first = ndps[0][0] if ndps else 0
    b[0:4] = sign
    b[4:6] = struct.pack("<H", hlen)
    b[6:8] = struct.pack("<H", 1)
    width = struct.calcsize(w)
    b[8:8 + width] = struct.pack(w, length)
    b[8 + width:8 + 2 * width] = struct.pack(w, first)
    for at, is_crc, next_at, entries in ndps:
        size = fixed + 2 * width * (len(entries) + 1)
        b[at:at + 4] = crc if is_crc else ndp
        b[at + 4:at + 6] = struct.pack("<H", size)
        b[at + nxt:at + nxt + width] = struct.pack(w, next_at)
        e = at + fixed
        for index, dlen in entries + [(0, 0)]:
            b[e:e + 2 * width] = struct.pack(w, index) + struct.pack(w, dlen)
            e += 2 * width
    return bytes(b)


SEEDS = {
    "ntb16_one": (0, block(NTB16, 400, [(12, False, 0, [(64, 60), (128, 98)])])),
    "ntb16_chain": (0, block(NTB16, 600, [(12, False, 200, [(64, 60)]),
                                         (200, False, 0, [(300, 64), (400, 14)])])),
    "ntb16_crc": (0, block(NTB16, 400, [(12, True, 100, [(40, 60)]),
                                       (100, False, 0, [(200, 60)])])),
    "ntb16_long": (0, block(NTB16, 2000, [(12, False, 0, [(32, 1600), (1700, 60)])])),
    "ntb32_chain": (1, block(NTB32, 1024, [(16, False, 64, [(200, 60), (300, 70)]),
                                          (64, False, 0, [(500, 100)])])),
}


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", required=True, help="corpus/cdc_ncm_ntb")
    out = pathlib.Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    for name, (pick, raw) in SEEDS.items():
        (out / name).write_bytes(bytes([pick]) + struct.pack("<H", 1514) + raw)
    print(f"wrote {len(SEEDS)} seeds to {out}")


if __name__ == "__main__":
    main()
