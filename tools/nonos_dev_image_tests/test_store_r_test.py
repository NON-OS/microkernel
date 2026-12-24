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
"""The image whose kernel names r-test carries the pack it places before
it starts R, in NONOS-TOOLS: the path pack.h reads by default is the one
the store group names, taken from the output of the r-test capsule, and
the seal lays it in the region, never in the store; an image without the
feature packs none; a release seal refuses the feature (the
pair R_TEST_FEATURE, R_TEST_GROUP in the refusal loop of
tools/nonos_seal/store.py); and the preflight names the group as the seal
does."""

import os
import re
import sys
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_preflight import store_groups as groups  # noqa: E402
from nonos_seal import capsules, media, store as image_store, test_region  # noqa: E402

FEATURE = "nonos-capsule-r-test"
RUNNER = ROOT / "userland/nonos_r/suite/pack.h"
STORE = {"linux": False, "media": False}
# The dev_only capsules the image of the case carries (ADR 0007).
SCOPE = {"attack", "echo", "sh", "shield-vectors", "r-test"}


def paths(development, enabled):
    was, cwd = (capsules.DEVELOPMENT, capsules.SCOPE), os.getcwd()
    capsules.DEVELOPMENT, capsules.SCOPE = development, SCOPE if development else None
    os.chdir(ROOT)
    try:
        with mock.patch.object(image_store, "zoneinfo_entries", return_value=[]):
            words = media.store_entries(STORE, "/caps", "/linux", [], enabled, "/out")
    finally:
        capsules.DEVELOPMENT, capsules.SCOPE = was
        os.chdir(cwd)
    return dict(w.split("=", 1) for w in words if w != "--entry")


def pack_path():
    return re.search(r'#define R_TEST_PACK "([^"]+)"', RUNNER.read_text()).group(1)


class RTestPackInRegion(unittest.TestCase):
    def test_the_image_with_the_feature_carries_the_pack_runner_c_reads(self):
        self.assertEqual(pack_path(), "/toolchains/r-test/r-test.pack")
        packed = paths(True, {FEATURE})
        self.assertEqual(packed[pack_path()], "/caps/r-test/share/r-test.pack")

    def test_the_seal_lays_the_pack_in_the_region_and_never_in_the_store(self):
        words = []
        for path, src in paths(True, {FEATURE}).items():
            words += ["--entry", f"{path}={src}"]
        store, region = test_region.split(words)
        self.assertEqual(region, [("r-test", "r-test.pack", "/caps/r-test/share/r-test.pack")])
        self.assertNotIn(pack_path(), [w.split("=", 1)[0] for w in store if w != "--entry"])

    def test_an_image_without_the_feature_packs_none(self):
        for development in (True, False):
            self.assertNotIn(pack_path(), paths(development, set()))

    def test_a_release_with_the_feature_is_refused(self):
        with self.assertRaisesRegex(SystemExit, "development images only"):
            paths(False, {FEATURE})

    def test_the_preflight_names_the_group_as_the_seal_does(self):
        self.assertEqual((groups.R_TEST_FEATURE, groups.R_TEST_GROUP),
                         (image_store.R_TEST_FEATURE, image_store.R_TEST_GROUP))
        self.assertEqual(groups.R_TEST_FEATURE, FEATURE)
        packs = lambda release, enabled: groups.R_TEST_GROUP in groups.packed({"release": release}, enabled)
        self.assertEqual([packs(False, {FEATURE}), packs(False, set()), packs(True, {FEATURE})], [True, False, False])


if __name__ == "__main__":
    unittest.main()
