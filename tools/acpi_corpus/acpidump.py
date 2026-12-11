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

"""the text output of acpidump back to the bytes of each table.

acpidump writes every table as a "SIG @ 0xADDR" line, then lines of
"OFFSET: XX XX ... ascii", sixteen bytes to a line, then a blank line. The
bytes come back exactly or not at all: a gap in the offsets, a byte that is
not hex, or a table whose own length field disagrees with the bytes given is
refused by name, never patched."""

import re

HEAD = re.compile(r"^(RSD PTR|[A-Za-z0-9_! ]{4}) @ 0x([0-9A-Fa-f]+)\s*$")
# the diagnostics of the acpidump, which it writes between the tables it dumps.
NOTE = re.compile(r"^(Firmware Warning|Firmware Error|ACPI Warning|ACPI Error) \(ACPI\): ")
ROW = re.compile(r"^\s*([0-9A-Fa-f]+): ((?:[0-9A-Fa-f]{2} ){1,16})")


class Refused(ValueError):
    def __init__(self, name, line, detail=""):
        super().__init__(f"line {line}: {name}" + (f": {detail}" if detail else ""))
        self.name, self.line = name, line


def tables(text):
    """[(signature, address, bytes)] in file order. The RSDP, which
    acpidump heads "RSD PTR" or (older releases) "RSD ", is returned as RSDP."""
    out, sig, addr, data, start = [], None, 0, bytearray(), 0
    for number, line in enumerate(text.splitlines(), 1):
        head = HEAD.match(line)
        if head:
            if sig is not None:
                out.append(close(sig, addr, data, start))
            sig = "RSDP" if head.group(1) in ("RSD PTR", "RSD ") else head.group(1)
            addr, data, start = int(head.group(2), 16), bytearray(), number
            continue
        row = ROW.match(line)
        if row:
            if sig is None:
                raise Refused("bytes-before-header", number)
            offset = int(row.group(1), 16)
            if offset != len(data):
                raise Refused("offset-gap", number, f"{offset:#x} after {len(data):#x} bytes")
            data += bytes.fromhex(row.group(2))
            continue
        if NOTE.match(line):
            continue
        if line.strip() and sig is not None and data:
            raise Refused("unreadable-line", number, line[:60])
    if sig is not None:
        out.append(close(sig, addr, data, start))
    return out


def close(sig, addr, data, line):
    """One table, checked against its own header. RSDP has no length at
    offset 4 and FACS no checksum; both keep every byte they were given."""
    if sig == "RSDP":
        if bytes(data[:8]) != b"RSD PTR ":
            raise Refused("signature-mismatch", line, f"RSDP holds {bytes(data[:8])!r}")
        return sig, addr, bytes(data)
    if len(data) < 8:
        raise Refused("short-table", line, f"{sig}: {len(data)} bytes")
    if bytes(data[:4]) != sig.encode("latin-1"):
        raise Refused("signature-mismatch", line, f"{sig} holds {bytes(data[:4])!r}")
    length = int.from_bytes(data[4:8], "little")
    if length != len(data):
        raise Refused("length-mismatch", line, f"{sig}: header says {length}, {len(data)} given")
    return sig, addr, bytes(data)


def checksum_ok(table):
    """The ACPI rule: every byte of the table sums to zero, mod 256."""
    return sum(table) & 0xFF == 0
