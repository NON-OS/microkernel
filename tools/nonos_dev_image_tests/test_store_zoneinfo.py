# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Native time zone assets, the pack of compiled zones among them, are
required in each sealed image profile."""

import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import capsules, store  # noqa: E402


class TimeZoneStore(unittest.TestCase):
    def setUp(self):
        self.data = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.enterContext(mock.patch.dict(os.environ, {"NONOS_TIMEZONE_DATA": str(self.data)}))
        self.out = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (self.data / "tzdata.zi").write_text("# version 2026a\n")
        (self.data / "leap-seconds.list").write_text("# leap seconds fixture\n")
        (self.data / "UTC").write_bytes(b"TZif2" + bytes(50))

    def test_native_paths_are_present_without_linux_or_dev_test_data(self):
        settings = {"demo": False, "media": False, "linux": False}
        expected = {
            f"/usr/share/zoneinfo/{file}": str(self.data / file)
            for file in ("tzdata.zi", "leap-seconds.list")
        }
        expected["/usr/share/zoneinfo/tzdata"] = str(self.out / "zoneinfo" / "tzdata")
        cwd = os.getcwd()
        self.addCleanup(os.chdir, cwd)
        os.chdir(ROOT)
        for development in (False, True):
            scope = {"attack", "echo", "sh", "shield-vectors"} if development else None
            with self.subTest(development=development), mock.patch.object(capsules, "DEVELOPMENT", development), \
                    mock.patch.object(capsules, "SCOPE", scope):
                words = store.store_entries(settings, "/caps", "/linux", [], set(), str(self.out))
                entries = dict(piece.split("=", 1) for piece in words if piece != "--entry")
                self.assertEqual({key: value for key, value in entries.items()
                                  if key.startswith("/usr/share/zoneinfo/")}, expected)
                self.assertNotIn("/go_tests/zoneinfo.zip", entries)

    def test_missing_data_directory_stops_the_seal(self):
        del os.environ["NONOS_TIMEZONE_DATA"]
        with self.assertRaisesRegex(SystemExit, "requires the pinned seal environment"):
            store.zoneinfo_entries(str(self.out))

    def test_missing_and_empty_files_stop_the_seal(self):
        (self.data / "leap-seconds.list").unlink()
        with self.assertRaisesRegex(SystemExit, r"missing or empty: leap-seconds\.list"):
            store.zoneinfo_entries(str(self.out))
        (self.data / "tzdata.zi").write_text("")
        with self.assertRaisesRegex(SystemExit, r"missing or empty: tzdata\.zi"):
            store.zoneinfo_entries(str(self.out))
