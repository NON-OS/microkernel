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

"""A laptop's battery and AC adapter for a QEMU guest: an SSDT that QEMU adds
to the guest's ACPI tables, so the ACPI capsule, the Power card and the bar
read a charge the way they would on a laptop. QEMU's q35 has no battery.

  python3 tools/nonos_qemu/battery.py --percent 5 --out /tmp/bat.aml
  NONOS_QEMU_EXTRA="-acpitable file=/tmp/bat.aml" nix run .#qemu

The table holds one battery, \\_SB.NBAT (PNP0C0A), with fixed _STA, _BIF and
_BST, and one adapter, \\_SB.NADP (ACPI0003), whose _PSR says it is plugged
in or not. The charge is fixed for the run. Warning is at 10% and low at 2%,
so a discharging battery at 2% or less powers the guest off, as a laptop
would; 3% and up only says it is low.
"""

import argparse
import struct
import sys

FULL_MWH = 50_000
WARNING_PCT = 10
LOW_PCT = 2
VOLTAGE_MV = 11_400


def pkglen(n):
    """An AML PkgLength for `n` bytes that follow it, the length counting itself."""
    if n + 1 < 0x40:
        return bytes([n + 1])
    for extra in (1, 2, 3):
        total = n + 1 + extra
        if total < 1 << (4 + 8 * extra):
            rest = total >> 4
            return bytes([extra << 6 | total & 0xF]) + rest.to_bytes(extra, "little")
    raise ValueError("too long for a PkgLength")


def seg(name):
    """A four-character NameSeg, padded with underscores."""
    assert 1 <= len(name) <= 4 and name.replace("_", "").isalnum(), name
    return name.ljust(4, "_").encode()


def path(p):
    """`\\_SB` and the like: the root prefix, then one segment."""
    return (b"\\" + seg(p[1:])) if p.startswith("\\") else seg(p)


def integer(v):
    if v in (0, 1):
        return bytes([v])
    for op, size in ((0x0A, 1), (0x0B, 2), (0x0C, 4), (0x0E, 8)):
        if v < 1 << (8 * size):
            return bytes([op]) + v.to_bytes(size, "little")
    raise ValueError(v)


def string(s):
    return b"\x0d" + s.encode("ascii") + b"\x00"


def package(elements):
    body = bytes([len(elements)]) + b"".join(elements)
    return b"\x12" + pkglen(len(body)) + body


def name(n, value):
    return b"\x08" + seg(n) + value


def method(n, body):
    inner = seg(n) + b"\x00" + body
    return b"\x14" + pkglen(len(inner)) + inner


def returns(value):
    return b"\xa4" + value


def device(n, body):
    inner = seg(n) + body
    return b"\x5b\x82" + pkglen(len(inner)) + inner


def scope(p, body):
    inner = path(p) + body
    return b"\x10" + pkglen(len(inner)) + inner


def eisa(id7):
    """An EISA id such as PNP0C0A, compressed as ACPI's EisaId() does."""
    c = [ord(ch) - 0x40 for ch in id7[:3]]
    v = (c[0] << 26 | c[1] << 21 | c[2] << 16 | int(id7[3:], 16)).to_bytes(4, "big")
    return int.from_bytes(v, "little")


def table(body, oem_table=b"BATTERY "):
    """The SSDT: its header, checksummed so every byte sums to zero."""
    head = struct.pack("<4sIBB6s8sI4sI", b"SSDT", 36 + len(body), 2, 0, b"NONOS ",
                       oem_table, 1, b"NONS", 1)
    raw = bytearray(head + body)
    raw[9] = (-sum(raw)) & 0xFF
    return bytes(raw)


def state_bits(charging, ac):
    """_BST's state: 2 charging, 1 discharging, neither while held on the charger."""
    return 2 if charging else (0 if ac else 1)


def ssdt(percent, charging=False, ac=None):
    """The table for a battery at `percent`. `ac` defaults to plugged in while
    charging and unplugged otherwise; a battery charging off the charger is refused."""
    if not 0 <= percent <= 100:
        raise ValueError("a charge is 0 to 100")
    ac = charging if ac is None else ac
    if charging and not ac:
        raise ValueError("a battery charges only on the charger")
    left = FULL_MWH * percent // 100
    bif = package([integer(0), integer(FULL_MWH), integer(FULL_MWH), integer(1),
                   integer(VOLTAGE_MV), integer(FULL_MWH * WARNING_PCT // 100),
                   integer(FULL_MWH * LOW_PCT // 100), integer(500), integer(500),
                   string("QEMU-BAT"), string("0001"), string("LION"), string("NONOS")])
    bst = package([integer(state_bits(charging, ac)), integer(1500 if charging or not ac else 0),
                   integer(left), integer(VOLTAGE_MV)])
    bat = (name("_HID", integer(eisa("PNP0C0A"))) + name("_UID", integer(1))
           + method("_STA", returns(integer(0x1F))) + method("_BIF", returns(bif))
           + method("_BST", returns(bst)))
    adp = name("_HID", string("ACPI0003")) + method("_PSR", returns(integer(int(ac))))
    return table(scope("\\_SB", device("NBAT", bat) + device("NADP", adp)))


def main(argv=None):
    a = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    a.add_argument("--percent", type=int, required=True)
    a.add_argument("--charging", action="store_true")
    a.add_argument("--ac", choices=("on", "off"), help="default: on while charging")
    a.add_argument("--out", required=True)
    o = a.parse_args(argv)
    ac = None if o.ac is None else o.ac == "on"
    with open(o.out, "wb") as f:
        f.write(ssdt(o.percent, o.charging, ac))
    print(f'NONOS_QEMU_EXTRA="-acpitable file={o.out}"')
    return 0


if __name__ == "__main__":
    sys.exit(main())
