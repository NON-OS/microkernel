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

"""The store of the stage lane (ADR 0004) fits the 96 MiB cap with no cap
raised: the copy leaves out the Linux tools, which no attack reads, and
keeps the 16 MiB stage_pad, the point of the lane."""

import os
import re
import sys
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_dev_image import features, stage_store  # noqa: E402
from nonos_seal import store as image_store  # noqa: E402

TOML = (ROOT / "nonos.toml").read_text()


def store_table(text):
    return text.split("\n[store]\n", 1)[1].split("\n[", 1)[0]


class StageStoreFit(unittest.TestCase):
    def test_the_lane_leaves_out_the_linux_tools_alone(self):
        out = stage_store.with_store(TOML, features.STAGE_STORE_OFF)
        self.assertEqual(features.STAGE_STORE_OFF, ("linux",))
        self.assertRegex(store_table(out), r"(?m)^linux = false\b")
        changed = [a for a, b in zip(TOML.splitlines(), out.splitlines()) if a != b]
        self.assertEqual(len(changed), 1)
        self.assertEqual(len(TOML.splitlines()), len(out.splitlines()))

    def test_a_key_already_false_or_absent_ends_false_and_a_copy_without_store_stops(self):
        off = TOML.replace("\nlinux = true", "\nlinux = false")
        self.assertEqual(stage_store.with_store(off, ("linux",)), off)
        gone = re.sub(r"(?m)^linux = true.*\n", "", TOML)
        self.assertRegex(store_table(stage_store.with_store(gone, ("linux",))), r"(?m)^linux = false$")
        with self.assertRaises(SystemExit):
            stage_store.with_store(TOML.replace("\n[store]\n", "\n[storage]\n"), ("linux",))

    def test_the_seal_then_packs_no_linux_tool(self):
        store = {k: False for k in features.STAGE_STORE_OFF}
        was = os.getcwd()
        os.chdir(ROOT)
        try:
            with mock.patch.object(image_store, "zoneinfo_entries", return_value=[]), \
                    mock.patch.object(image_store.subprocess, "run"), \
                    mock.patch.object(image_store.capsules, "DEVELOPMENT", False):
                words = image_store.store_entries(store, "c", "l", [], set(), "o")
        finally:
            os.chdir(was)
        self.assertFalse([w for w in words if w.startswith("/linux/")])

    def test_the_stage_lane_writes_the_store_of_the_copy(self):
        body = Path(features.__file__).read_text()
        lane = body.split("def stage_lane():", 1)[1].split("\ndef ", 1)[0]
        self.assertTrue(re.search(r"with_store\(toml\.read_text\(\), STAGE_STORE_OFF\)", lane))
        self.assertLess(lane.index("with_store("), lane.index("catalogue_add("))

if __name__ == "__main__":
    unittest.main()
