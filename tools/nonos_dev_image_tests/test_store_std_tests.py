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
"""The std test suite goes into the store of a development image only when
nonos.toml [store] asks for std_tests; a release seal that asks for it is
refused outright, never sealed without the group: the
seal store_entries over the committed store.json, its ELF taken from the
the output of capsule set as every capsule is."""

import os
import sys
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import capsules, media, store as image_store  # noqa: E402

CATALOGUE = [{"dir": "userland/capsule_std_tests", "target": "x86_64-nonos-user", "bin": "std_tests",
              "slug": "std-tests"}]
# The dev_only capsules the image of the case carries (ADR 0007).
SCOPE = {"attack", "echo", "sh", "shield-vectors", "std-tests"}


def paths(store, development):
    was, cwd = (capsules.DEVELOPMENT, capsules.SCOPE), os.getcwd()
    capsules.DEVELOPMENT, capsules.SCOPE = development, SCOPE if development else None
    os.chdir(ROOT)
    try:
        with mock.patch.object(image_store, "zoneinfo_entries", return_value=[]):
            words = media.store_entries(store, "/caps", "/linux", CATALOGUE, set(), "/out")
    finally:
        capsules.DEVELOPMENT, capsules.SCOPE = was
        os.chdir(cwd)
    return dict(w.split("=", 1) for w in words if w != "--entry")


class StdTestsInStore(unittest.TestCase):
    def test_only_a_development_image_that_asks_carries_it(self):
        base = {"linux": False, "media": False}
        asked = paths({**base, "std_tests": True}, True)
        self.assertEqual(asked["/capsules/std_tests.elf"], "/caps/std-tests/std_tests")
        for ext in ("nonos_id_cert.bin", "manifest.bin", "zk_trailer.bin"):
            self.assertIn(f"/capsules/std_tests.{ext}", asked)
        self.assertNotIn("/capsules/std_tests.elf", paths(base, True))
        self.assertNotIn("/capsules/std_tests.elf", paths(base, False))

    def test_a_release_that_asks_for_it_is_refused(self):
        with self.assertRaisesRegex(SystemExit, "development images only"):
            paths({"linux": False, "media": False, "std_tests": True}, False)


if __name__ == "__main__":
    unittest.main()
