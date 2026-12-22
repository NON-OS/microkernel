# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The compiled zones the seal reads from the pinned time zone data
(tools/nonos_seal/zone_files.py): regular files inside the data only."""

import os
import sys
import tempfile
import threading
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import zone_files  # noqa: E402


class ZoneData:
    """Time zone data of three zones, as the tests of the seal start from."""

    def setUp(self):
        self.data = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (self.data / "tzdata.zi").write_text("# version 2026d\n")
        (self.data / "leap-seconds.list").write_text("# not a zone\n")
        self.zone("UTC", b"TZif2 utc")
        self.zone("America/Los_Angeles", b"TZif2 los angeles")
        self.zone("Etc/GMT+5", b"TZif2 gmt+5")

    def zone(self, name, body):
        path = self.data / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(body)


class ZoneFiles(ZoneData, unittest.TestCase):
    def test_posix_right_and_links_out_are_left_out(self):
        (self.data / "posix").mkdir()
        os.symlink("../UTC", self.data / "posix" / "UTC")
        self.zone("right/UTC", b"TZif2 right utc")
        away = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (away / "zone").write_bytes(b"TZif2 outside")
        os.symlink(away / "zone", self.data / "Outside")
        os.symlink("../../" + os.path.relpath(away / "zone", self.data.parent), self.data / "Etc" / "Climbs")
        os.symlink(self.data / "UTC", away / "back")
        os.symlink(away / "back", self.data / "OutAndBack")
        os.symlink(away, self.data / "Away")
        os.symlink("Away/zone", self.data / "ThroughLinkedDir")
        self.assertEqual(sorted(zone_files.zones(self.data)), ["America/Los_Angeles", "Etc/GMT+5", "UTC"])

    def test_a_link_inside_is_followed_hop_by_hop(self):
        os.symlink("America/Los_Angeles", self.data / "Hop")
        os.symlink("Hop", self.data / "TwoHops")
        found = zone_files.zones(self.data)
        self.assertEqual(found["TwoHops"], b"TZif2 los angeles")

    def test_a_fifo_is_left_out_without_waiting(self):
        os.mkfifo(self.data / "Fifo")
        found = {}
        reader = threading.Thread(target=lambda: found.update(zone_files.zones(self.data)), daemon=True)
        reader.start()
        reader.join(10)
        self.assertFalse(reader.is_alive(), "the seal waits on a FIFO in the data")
        self.assertNotIn("Fifo", found)

    def test_a_link_round_in_a_circle_is_left_out(self):
        os.symlink("Circle", self.data / "Circle")
        self.assertNotIn("Circle", zone_files.zones(self.data))

    def test_data_that_cannot_be_read_stops_the_seal(self):
        with self.assertRaisesRegex(SystemExit, "cannot be read"):
            zone_files.zones(self.data / "nowhere")
        os.symlink("Nothing", self.data / "Dangling")
        self.assertNotIn("Dangling", zone_files.zones(self.data))
        opened = os.open

        def refused(path, flags):
            if str(path).endswith("Etc/GMT+5"):
                raise PermissionError(13, "Permission denied", str(path))
            return opened(path, flags)

        with mock.patch.object(zone_files.os, "open", refused), \
                self.assertRaisesRegex(SystemExit, "cannot be read.*GMT"):
            zone_files.zones(self.data)

    def test_a_name_the_library_cannot_read_stops_the_seal(self):
        for name in ("Bad.Name", "Area/" + "L" * 35, "-Lead"):
            with self.subTest(name=name):
                self.zone(name, b"TZif2 bad")
                with self.assertRaisesRegex(SystemExit, "a zone name the C library cannot read"):
                    zone_files.zones(self.data)
                (self.data / name).unlink()
        self.zone("Area/" + "L" * 34, b"TZif2 39 bytes")
        self.assertIn("Area/" + "L" * 34, zone_files.zones(self.data))

    def test_an_oversized_zone_stops_the_seal(self):
        self.zone("Big", b"TZif" + bytes(zone_files.MAX_ZONE - 4))
        self.assertIn("Big", zone_files.zones(self.data))
        self.zone("Big", b"TZif" + bytes(zone_files.MAX_ZONE - 3))
        with self.assertRaisesRegex(SystemExit, "a compiled zone over"):
            zone_files.zones(self.data)

    def test_data_without_utc_stops_the_seal(self):
        (self.data / "UTC").unlink()
        with self.assertRaisesRegex(SystemExit, "no compiled UTC"):
            zone_files.zones(self.data)

    def test_too_many_zones_stop_the_seal(self):
        for n in range(zone_files.MAX_ZONES - 3):
            self.zone(f"Many/Z{n}", b"TZif2 many")
        self.assertEqual(len(zone_files.zones(self.data)), zone_files.MAX_ZONES)
        self.zone("Many/Over", b"TZif2 many")
        with self.assertRaisesRegex(SystemExit, "the C library reads at most"):
            zone_files.zones(self.data)


if __name__ == "__main__":
    unittest.main()
