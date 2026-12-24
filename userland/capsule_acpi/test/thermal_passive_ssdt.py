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
"""The SSDT of the thermal-passive boot row, from the source below: one
thermal zone whose temperature is past its passive trip point and below its
hot and critical ones, so the ACPI service says the zone has reached the
point where the processors are to slow down, and nothing shuts down (a word
at _HOT or _CRT does: critical_watch.rs). QEMU loads the table with
-acpitable (the lane acpi=thermal-passive, tools/nonos_qemu/lane_devices.py).

    python3 thermal_passive_ssdt.py           writes thermal-passive.aml
    python3 thermal_passive_ssdt.py --check   exits 1 if the file differs

Every temperature is in tenths of a kelvin, as ACPI gives them (11.4);
0 degrees C is 2731.5 tenths."""

import sys
from pathlib import Path

OUT = Path(__file__).with_name("thermal-passive.aml")

# The source: DefinitionBlock ("", "SSDT", 2, "NONOS", "TZPASSIV", 1)
# { Scope (\_TZ) { ThermalZone (TZPV) { Method (_xxx) { Return (value) } } } }
ZONE = "TZPV"
TRIPS = (
    ("_TMP", 3332),  # 60.0 C: the reading
    ("_PSV", 3232),  # 50.0 C: passive cooling, reached
    ("_HOT", 3632),  # 90.0 C: not reached
    ("_CRT", 3732),  # 100.0 C: not reached
)
OEM_ID = b"NONOS "
TABLE_ID = b"TZPASSIV"
CREATOR_ID = b"NONO"
HEADER_LEN = 36


def pkg_length(body):
    """PkgLength (ACPI 6.5, 20.2.4): the length counts its own bytes."""
    n = len(body)
    if n + 1 < 0x40:
        return bytes([n + 1]) + body
    if n + 2 < 0x1000:
        total = n + 2
        return bytes([0x40 | (total & 0x0F), total >> 4]) + body
    raise ValueError("body too long for this fixture")


def seg(name):
    b = name.encode("ascii")
    if len(b) != 4:
        raise ValueError(f"name {name!r} is not one segment")
    return b


def word(v):
    return bytes([0x0B]) + v.to_bytes(2, "little")  # WordPrefix


def method(name, body):
    return bytes([0x14]) + pkg_length(seg(name) + bytes([0x00]) + body)  # MethodOp, no args


def ret(value):
    return bytes([0xA4]) + value  # ReturnOp


def thermal_zone(name, body):
    return bytes([0x5B, 0x85]) + pkg_length(seg(name) + body)  # ExtOpPrefix ThermalZoneOp


def scope(path, body):
    return bytes([0x10]) + pkg_length(path + body)  # ScopeOp


def table(signature, revision, body):
    length = HEADER_LEN + len(body)
    head = bytearray(signature + length.to_bytes(4, "little") + bytes([revision, 0]) + OEM_ID
                     + TABLE_ID + (1).to_bytes(4, "little") + CREATOR_ID + (1).to_bytes(4, "little"))
    head[9] = (-sum(head + body)) & 0xFF
    return bytes(head) + body


def ssdt():
    zone = thermal_zone(ZONE, b"".join(method(n, ret(word(v))) for n, v in TRIPS))
    return table(b"SSDT", 2, scope(b"\\_TZ_", zone))


def main(argv):
    made = ssdt()
    if argv[1:] == ["--check"]:
        same = OUT.exists() and OUT.read_bytes() == made
        print(f"{OUT.name}: {'matches its source' if same else 'differs from its source'}")
        return 0 if same else 1
    if argv[1:]:
        print(__doc__)
        return 2
    OUT.write_bytes(made)
    print(f"{OUT.name}: {len(made)} bytes")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
