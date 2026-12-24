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
"""Two SSDTs the ACPI boot rows load beside their own, from the source below,
each by QEMU with -acpitable (tools/nonos_qemu/lane_devices.py): lid-open.aml
on the lane acpi-thermal-passive, unread.aml on the lane acpi-loop.

lid-open.aml: a lid whose _LID says open, so the ACPI service reads it and
tells the kernel (buttons/lid.rs: "lid open").

unread.aml: a lid whose _LID answers a string, and a battery that _STA says
is there, whose _BIF says what it holds and whose _BST answers a string, so
the ACPI service says in plain words a lid that cannot be read
(buttons/lid_rule.rs) and a battery whose charge cannot be
(power/unread_words.rs). On the same table, a device whose PCI interrupt
routing table (_PRT) holds one good entry and one whose pin is past INTD,
so the service keeps the first and says in plain words why it refused the
second (boot/prt_words.rs). Nothing is routed by it: the routes are only
reported and counted.

    python3 firmware_unread_ssdt.py           writes both
    python3 firmware_unread_ssdt.py --check   exits 1 if a file differs"""

import importlib.util
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
_spec = importlib.util.spec_from_file_location("thermal_passive_ssdt", HERE / "thermal_passive_ssdt.py")
aml = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(aml)

LID_OPEN = HERE / "lid-open.aml"
UNREAD = HERE / "unread.aml"

LID_HID = 0x0D0CD041  # EisaId ("PNP0C0D"), a lid
BATTERY_HID = 0x0A0CD041  # EisaId ("PNP0C0A"), a control-method battery
# _STA: present, enabled, shown, functioning, and a battery there (6.3.7).
BATTERY_STA = 0x1F
# _BIF (10.2.2.1): mWh; design, last full; rechargeable; mV; warning, low;
# two granularities; model, serial, type, OEM.
BIF = (0, 50000, 45000, 1, 11100, 4500, 1500, 100, 100)
BIF_TEXT = ("NONOS TEST", "1", "LION", "NONOS")


def string(text):
    return bytes([0x0D]) + text.encode("ascii") + b"\x00"  # StringPrefix


def lid(lid_answer):
    body = aml.name("_HID", aml.dword(LID_HID)) + aml.method("_LID", aml.ret(lid_answer))
    return aml.device("LID9", body)


def battery():
    bif = aml.package([aml.dword(v) for v in BIF] + [string(t) for t in BIF_TEXT])
    body = (aml.name("_HID", aml.dword(BATTERY_HID))
            + aml.method("_STA", aml.ret(aml.byte(BATTERY_STA)))
            + aml.method("_BIF", aml.ret(bif))
            + aml.method("_BST", aml.ret(string("unknown"))))
    return aml.device("BAT9", body)


# _PRT (6.2.13): address (device in the high word, 0xFFFF any function),
# pin (0 to 3, INTA to INTD), source (0: the index is a GSI), index.
PRT_KEPT = (0x0000FFFF, 0, 0, 16)
PRT_REFUSED = (0x0001FFFF, 7, 0, 17)


def prt_entry(entry):
    address, pin, source, index = entry
    return aml.package([aml.dword(address), aml.byte(pin), aml.byte(source), aml.byte(index)])


def routes():
    table = aml.package([prt_entry(PRT_KEPT), prt_entry(PRT_REFUSED)])
    return aml.device("PRT9", aml.name("_PRT", table))


def ssdt(table_id, devices):
    body = aml.scope(b"\\_SB_", devices)
    old = aml.TABLE_ID
    aml.TABLE_ID = table_id
    try:
        return aml.table(b"SSDT", 2, body)
    finally:
        aml.TABLE_ID = old


def lid_open():
    return ssdt(b"LIDOPEN ", lid(aml.byte(1)))


def unread():
    return ssdt(b"UNREAD  ", lid(string("open")) + battery() + routes())


def main(argv):
    made = {LID_OPEN: lid_open(), UNREAD: unread()}
    if "--check" in argv:
        stale = [p.name for p, b in made.items() if not p.exists() or p.read_bytes() != b]
        if stale:
            print("stale: " + ", ".join(stale) + "; run python3 firmware_unread_ssdt.py")
            return 1
        return 0
    for p, b in made.items():
        p.write_bytes(b)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
