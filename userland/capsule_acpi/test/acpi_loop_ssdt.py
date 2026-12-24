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
"""The two SSDTs of the acpi-loop boot row, from the source below: firmware
whose code never ends. The first loops for ever while it loads, so the
ACPI service cuts it short at the evaluation budget and loads the rest;
the second loads, and its two devices' _INI loop for ever, one busy and one
asleep, so the step and the time budgets end them and boot goes on. QEMU
loads both with -acpitable (the lane acpi-loop,
tools/nonos_qemu/lane_devices.py).

    python3 acpi_loop_ssdt.py           writes loop-load.aml and loop-ini.aml
    python3 acpi_loop_ssdt.py --check   exits 1 if either file differs"""

import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
LOAD = HERE / "loop-load.aml"
INI = HERE / "loop-ini.aml"

# The sources:
#   DefinitionBlock ("", "SSDT", 2, "NONOS", "LOOPLOAD", 1) { While (One) { } }
#   DefinitionBlock ("", "SSDT", 2, "NONOS", "LOOPINI ", 1) {
#     Scope (\_SB) {
#       Device (LPBZ) { Name (_HID, "NONS0001")  Method (_INI) { While (One) { } } }
#       Device (LPSL) { Name (_HID, "NONS0002")
#                       Method (_INI) { While (One) { Sleep (1000) } } }
#     }
#   }
BUSY = ("LPBZ", "NONS0001")
ASLEEP = ("LPSL", "NONS0002")
SLEEP_MS = 1000
OEM_ID = b"NONOS "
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


def string(s):
    return bytes([0x0D]) + s.encode("ascii") + b"\x00"  # StringPrefix


def forever(body):
    return bytes([0xA2]) + pkg_length(bytes([0x01]) + body)  # WhileOp, predicate OneOp


def sleep(ms):
    return bytes([0x5B, 0x22, 0x0B]) + ms.to_bytes(2, "little")  # SleepOp, WordPrefix


def device(name_seg, hid, body):
    inner = seg(name_seg) + bytes([0x08]) + seg("_HID") + string(hid) + body  # NameOp _HID
    return bytes([0x5B, 0x82]) + pkg_length(inner)  # ExtOpPrefix DeviceOp


def method(name, body):
    return bytes([0x14]) + pkg_length(seg(name) + bytes([0x00]) + body)  # MethodOp, no args


def scope(path, body):
    return bytes([0x10]) + pkg_length(path + body)  # ScopeOp


def table(table_id, body):
    length = HEADER_LEN + len(body)
    head = bytearray(b"SSDT" + length.to_bytes(4, "little") + bytes([2, 0]) + OEM_ID
                     + table_id + (1).to_bytes(4, "little") + CREATOR_ID + (1).to_bytes(4, "little"))
    head[9] = (-sum(head + body)) & 0xFF
    return bytes(head) + body


def loop_load():
    return table(b"LOOPLOAD", forever(b""))


def loop_ini():
    busy = device(BUSY[0], BUSY[1], method("_INI", forever(b"")))
    asleep = device(ASLEEP[0], ASLEEP[1], method("_INI", forever(sleep(SLEEP_MS))))
    return table(b"LOOPINI ", scope(b"\\_SB_", busy + asleep))


def made():
    return {LOAD: loop_load(), INI: loop_ini()}


def main(argv):
    tables = made()
    if argv[1:] == ["--check"]:
        bad = [p.name for p, t in tables.items() if not p.exists() or p.read_bytes() != t]
        for p in tables:
            print(f"{p.name}: {'differs from its source' if p.name in bad else 'matches its source'}")
        return 1 if bad else 0
    if argv[1:]:
        print(__doc__)
        return 2
    for p, t in tables.items():
        p.write_bytes(t)
        print(f"{p.name}: {len(t)} bytes")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
