# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The pack of compiled zones (tools/nonos_seal/zone_pack.py), read back as
the C library reads it (userland/nonos_musl/overlay/src/nonos/zone_pack.c)."""

import os
import struct
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import zone_pack  # noqa: E402
from nonos_dev_image_tests.test_zone_files import ZoneData  # noqa: E402


def read_back(blob):
    """Name -> body, by the header and the rows, as zone_pack.c finds them."""
    magic, index, data, end = struct.unpack(">12sIII", blob[:24])
    assert magic.startswith(b"tzdata") and magic[11] == 0 and end == len(blob)
    found = {}
    for at in range(index, data, 52):
        name, start, length, _ = struct.unpack(">40sIII", blob[at:at + 52])
        found[name.rstrip(b"\0").decode()] = blob[data + start:data + start + length]
    return magic.rstrip(b"\0").decode(), found


class ZonePack(ZoneData, unittest.TestCase):
    def test_every_zone_reads_back_whole(self):
        release, found = read_back(zone_pack.pack(zone_pack.zones(self.data), zone_pack.version(self.data)))
        self.assertEqual(release, "tzdata2026d")
        self.assertEqual(list(found), sorted(found), "the rows are not in the order of their names")
        self.assertEqual(found, {"UTC": b"TZif2 utc", "America/Los_Angeles": b"TZif2 los angeles",
                                 "Etc/GMT+5": b"TZif2 gmt+5"})

    def test_a_link_shares_the_body(self):
        (self.data / "US").mkdir()
        os.symlink("../America/Los_Angeles", self.data / "US" / "Pacific")
        blob = zone_pack.pack(zone_pack.zones(self.data), "2026d")
        self.assertEqual(read_back(blob)[1]["US/Pacific"], b"TZif2 los angeles")
        self.assertEqual(blob.count(b"TZif2 los angeles"), 1)

    def test_a_release_the_header_cannot_hold_stops_the_seal(self):
        for line in ("# version 2026", "# version 2026ab", "# version fixture", "2026d"):
            with self.subTest(line=line):
                (self.data / "tzdata.zi").write_text(line + "\n")
                with self.assertRaisesRegex(SystemExit, "names no release"):
                    zone_pack.version(self.data)

    def test_two_writes_are_the_same_bytes(self):
        out = Path(self.enterContext(tempfile.TemporaryDirectory()))
        first = Path(zone_pack.write(self.data, out / "a" / "tzdata")).read_bytes()
        self.assertEqual(first, Path(zone_pack.write(self.data, out / "b" / "tzdata")).read_bytes())


if __name__ == "__main__":
    unittest.main()
