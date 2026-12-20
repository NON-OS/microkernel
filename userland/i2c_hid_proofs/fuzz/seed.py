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

"""Seed the hid_report_desc corpus with report descriptors of the shapes the
i2c-HID and SPI-HID drivers read (HID 1.11 items, written out here), each
in the target's input form: a 16-bit little-endian descriptor length, the
descriptor, then one report for it. The last seed places X and Y right at
the 16 KiB report limit, so the fuzzer starts at the bound it checks."""

import argparse
import pathlib
import struct

# A boot mouse: three buttons, X, Y and a wheel (HID 1.11 appendix E.10).
MOUSE = bytes([
    0x05, 0x01, 0x09, 0x02, 0xA1, 0x01, 0x09, 0x01, 0xA1, 0x00,
    0x05, 0x09, 0x19, 0x01, 0x29, 0x03, 0x15, 0x00, 0x25, 0x01,
    0x95, 0x03, 0x75, 0x01, 0x81, 0x02, 0x95, 0x01, 0x75, 0x05, 0x81, 0x01,
    0x05, 0x01, 0x09, 0x30, 0x09, 0x31, 0x09, 0x38, 0x15, 0x81, 0x25, 0x7F,
    0x75, 0x08, 0x95, 0x03, 0x81, 0x06, 0xC0, 0xC0,
])


def pad(padding_bits):
    """A touchpad, report ID 1: tip, contact ID, X and Y to 4095, contact
    count, after `padding_bits` of constant input."""
    d = [0x05, 0x0D, 0x09, 0x05, 0xA1, 0x01, 0x85, 0x01]
    if padding_bits:
        d += [0x75, 0x08, 0x96] + list(struct.pack("<H", padding_bits // 8)) + [0x81, 0x01]
    d += [0x09, 0x22, 0xA1, 0x02, 0x09, 0x42, 0x15, 0x00, 0x25, 0x01, 0x75, 0x01,
          0x95, 0x01, 0x81, 0x02, 0x75, 0x07, 0x81, 0x01, 0x09, 0x51, 0x75, 0x08,
          0x81, 0x02, 0x05, 0x01, 0x26, 0xFF, 0x0F, 0x75, 0x10, 0x09, 0x30, 0x09,
          0x31, 0x95, 0x02, 0x81, 0x02, 0xC0, 0x05, 0x0D, 0x09, 0x54, 0x25, 0x05,
          0x75, 0x08, 0x95, 0x01, 0x81, 0x02, 0xC0]
    return bytes(d)


def seed(desc, report):
    return struct.pack("<H", len(desc)) + desc + report


SEEDS = {
    "mouse": seed(MOUSE, bytes([0x01, 0x05, 0xFB, 0x01])),
    "pad": seed(pad(0), bytes([0x01, 0x01, 0x00, 0x00, 0x08, 0x00, 0x06, 0x01])),
    "pad_at_limit": seed(pad(16384 * 8 - 64), bytes([0x01]) + bytes(64)),
}


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", required=True, help="corpus/<target>")
    out = pathlib.Path(ap.parse_args().out)
    out.mkdir(parents=True, exist_ok=True)
    for name, data in SEEDS.items():
        (out / name).write_bytes(data)
    print(f"wrote {len(SEEDS)} seeds to {out}")


if __name__ == "__main__":
    main()
