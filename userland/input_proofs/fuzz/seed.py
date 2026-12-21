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

"""Seed the hid_layout corpus with report descriptors of the devices the USB
HID driver binds (HID 1.11 items, written out here), each in the target's
input form: a 16-bit little-endian descriptor length, the descriptor, then
one report. A layout the walk accepts is where every field bound is
checked, and a fuzzer starting from nothing reaches one only by luck."""

import argparse
import pathlib
import struct

# A boot keyboard: eight modifiers, a reserved byte, six key slots (HID 1.11
# appendix B.1, LEDs left out).
KEYBOARD = bytes([
    0x05, 0x01, 0x09, 0x06, 0xA1, 0x01, 0x05, 0x07, 0x19, 0xE0, 0x29, 0xE7,
    0x15, 0x00, 0x25, 0x01, 0x75, 0x01, 0x95, 0x08, 0x81, 0x02, 0x95, 0x01,
    0x75, 0x08, 0x81, 0x01, 0x95, 0x06, 0x75, 0x08, 0x15, 0x00, 0x25, 0x65,
    0x05, 0x07, 0x19, 0x00, 0x29, 0x65, 0x81, 0x00, 0xC0,
])

# A boot mouse: three buttons, X, Y and a wheel (HID 1.11 appendix B.2, the
# wheel added as most mice send it).
MOUSE = bytes([
    0x05, 0x01, 0x09, 0x02, 0xA1, 0x01, 0x09, 0x01, 0xA1, 0x00,
    0x05, 0x09, 0x19, 0x01, 0x29, 0x03, 0x15, 0x00, 0x25, 0x01,
    0x95, 0x03, 0x75, 0x01, 0x81, 0x02, 0x95, 0x01, 0x75, 0x05, 0x81, 0x01,
    0x05, 0x01, 0x09, 0x30, 0x09, 0x31, 0x09, 0x38, 0x15, 0x81, 0x25, 0x7F,
    0x75, 0x08, 0x95, 0x03, 0x81, 0x06, 0xC0, 0xC0,
])

# Consumer control, report ID 2: play/pause, volume up and down, mute as
# four one-bit variables, then four bits of padding.
MEDIA = bytes([
    0x05, 0x0C, 0x09, 0x01, 0xA1, 0x01, 0x85, 0x02, 0x15, 0x00, 0x25, 0x01,
    0x75, 0x01, 0x95, 0x04, 0x09, 0xCD, 0x09, 0xE9, 0x09, 0xEA, 0x09, 0xE2,
    0x81, 0x02, 0x95, 0x04, 0x81, 0x01, 0xC0,
])


def seed(desc, report):
    return struct.pack("<H", len(desc)) + desc + report


SEEDS = {
    "keyboard": seed(KEYBOARD, bytes([0x02, 0x00, 0x04, 0, 0, 0, 0, 0])),
    "mouse": seed(MOUSE, bytes([0x01, 0x05, 0xFB, 0x01])),
    "media": seed(MEDIA, bytes([0x02, 0x01])),
    "keyboard_and_media": seed(KEYBOARD + MEDIA, bytes([0x02, 0x04])),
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
