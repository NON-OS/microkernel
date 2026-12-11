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

"""The text reader: every table of every length from 8 to 80 bytes comes
back exactly, and every way the text of the acpidump can go wrong is refused by name."""

import unittest

from acpi_corpus.acpidump import Refused, checksum_ok, tables


def table(sig, length):
    return sig.encode() + length.to_bytes(4, "little") + bytes(range(length - 8))


def dump(sig, data, addr=0x1000, head=None):
    lines = [f"{head or sig} @ 0x{addr:016X}"]
    for at in range(0, len(data), 16):
        chunk = data[at:at + 16]
        lines.append(f"  {at:04X}: " + "".join(f"{b:02X} " for b in chunk).ljust(49)
                     + "".join(chr(b) if 32 <= b < 127 else "." for b in chunk))
    return "\n".join(lines) + "\n\n"


def refusal(text):
    try:
        tables(text)
    except Refused as e:
        return e.name
    return None


class Read(unittest.TestCase):
    def test_every_length_round_trips(self):
        for length in range(8, 81):
            data = table("SSDT", length)
            self.assertEqual(tables(dump("SSDT", data, 0x2000)), [("SSDT", 0x2000, data)], length)

    def test_many_tables_in_order(self):
        a, b = table("DSDT", 40), table("APIC", 52)
        self.assertEqual([s for s, _, _ in tables(dump("DSDT", a) + dump("APIC", b))], ["DSDT", "APIC"])

    def test_acpidump_notes_are_not_bytes(self):
        data = table("FACP", 33)
        text = dump("FACP", data).replace("\n\n", "\nFirmware Warning (ACPI): Incorrect checksum in table [FACP]\n\n")
        self.assertEqual(tables(text)[0][2], data)

    def test_rsdp_both_headings(self):
        rsdp = b"RSD PTR " + bytes(12)
        for head in ("RSD PTR", "RSD "):
            self.assertEqual(tables(dump("RSDP", rsdp, head=head))[0][:1], ("RSDP",), head)
        self.assertEqual(refusal(dump("RSDP", b"RSD PTX " + bytes(12), head="RSD PTR")), "signature-mismatch")

    def test_refusals(self):
        data = table("DSDT", 40)
        good = dump("DSDT", data)
        self.assertEqual(refusal("  0000: 44 53 44 54\n"), "bytes-before-header")
        self.assertEqual(refusal(good.replace("  0010:", "  0020:")), "offset-gap")
        self.assertEqual(refusal(dump("DSDT", data[:-1])), "length-mismatch")
        self.assertEqual(refusal(dump("SSDT", data)), "signature-mismatch")
        self.assertEqual(refusal(dump("DSDT", data[:6])), "short-table")
        self.assertEqual(refusal(good.replace("  0010:", "  garbage here\n  0010:")), "unreadable-line")

    def test_checksum(self):
        data = bytearray(table("SSDT", 36))
        data[9] = (data[9] - sum(data)) & 0xFF
        self.assertTrue(checksum_ok(bytes(data)))
        data[20] ^= 1
        self.assertFalse(checksum_ok(bytes(data)))


if __name__ == "__main__":
    unittest.main()
