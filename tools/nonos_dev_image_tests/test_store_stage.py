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
"""The image of the stage lane (ADR 0004, tools/nonos-dev-image --stage):
its kernel takes the stage features, which each name a feature of the
kernel; its installer, in the copy only, nonos-staged-load; and its store
the two images the stage tests ask the installer to load, stage_pad and
stage_page, from the output of the capsule set, where the kernel starts the
stage reaper. An image without it packs neither; a release seal refuses it;
the preflight and the flake name the group as the seal does."""

import json
import os
import sys
import tomllib
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_dev_image import catalogue as copy_catalogue, cli, features, kernel_fit  # noqa: E402
from nonos_preflight import store_groups as groups  # noqa: E402
from nonos_seal import capsules, media, store as image_store  # noqa: E402

FEATURE = "nonos-capsule-stage-reaper"
STORE = {"linux": False, "media": False}
BINS = ("stage_pad", "stage_page")
CATALOGUE = [{"dir": f"userland/capsule_{b}", "target": "x86_64-nonos-user", "bin": b, "slug": b.replace("_", "-")}
             for b in BINS]
SCOPE = {"attack", "echo", "sh", "shield-vectors", "spawn-proof", "stage-pad", "stage-page", "stage-reaper"}


def paths(development, enabled):
    was, cwd = (capsules.DEVELOPMENT, capsules.SCOPE), os.getcwd()
    capsules.DEVELOPMENT, capsules.SCOPE = development, SCOPE if development else None
    os.chdir(ROOT)
    try:
        with mock.patch.object(image_store, "zoneinfo_entries", return_value=[]):
            words = media.store_entries(STORE, "/caps", "/linux", CATALOGUE, enabled, "/out")
    finally:
        capsules.DEVELOPMENT, capsules.SCOPE = was
        os.chdir(cwd)
    return dict(w.split("=", 1) for w in words if w != "--entry")


class StageStore(unittest.TestCase):
    def test_the_image_with_the_reaper_carries_both_images_and_their_records(self):
        packed = paths(True, {FEATURE})
        for b in BINS:
            self.assertEqual(packed[f"/capsules/{b}.elf"], f"/caps/{b.replace('_', '-')}/{b}")
            for rec in ("nonos_id_cert", "manifest", "zk_trailer"):
                self.assertIn(f"/capsules/{b}.{rec}.bin", packed)

    def test_an_image_without_the_reaper_packs_neither(self):
        for development in (True, False):
            self.assertFalse([p for p in paths(development, set()) if "/capsules/stage_" in p])

    def test_a_release_with_the_reaper_is_refused(self):
        with self.assertRaisesRegex(SystemExit, "development images only"):
            paths(False, {FEATURE})

    def test_the_preflight_and_the_flake_name_the_group_as_the_seal_does(self):
        self.assertEqual((groups.STAGE_FEATURE, groups.STAGE_GROUP),
                         (image_store.STAGE_FEATURE, image_store.STAGE_GROUP))
        self.assertEqual(groups.STAGE_FEATURE, FEATURE)
        packs = lambda release, enabled: groups.STAGE_GROUP in groups.packed({"release": release}, enabled)
        self.assertEqual([packs(False, {FEATURE}), packs(False, set()), packs(True, {FEATURE})], [True, False, False])
        self.assertIn(f'lib.optional (dev && on "{FEATURE}") "stage"', (ROOT / "tools/nix/image.nix").read_text())


class StageImage(unittest.TestCase):
    def test_the_kernel_features_are_the_kernels_and_start_the_reaper(self):
        cargo = tomllib.loads((ROOT / "Cargo.toml").read_text())["features"]
        self.assertEqual([f for f in features.STAGE_FEATURES if f not in cargo], [])
        self.assertIn(FEATURE, features.STAGE_FEATURES)
        self.assertIn("nonos-capsule-spawn-proof", features.STAGE_FEATURES)

    def test_the_installer_of_the_copy_takes_its_feature_once(self):
        entries = [{"slug": "installer", "cargo_features": ""}, {"slug": "vfs", "cargo_features": ""}]
        once = copy_catalogue.with_cargo_feature(json.loads(json.dumps(entries)), ("installer",), "nonos-staged-load")
        self.assertEqual([e["cargo_features"] for e in once], ["nonos-staged-load", ""])
        self.assertIn("nonos-staged-load = []", (ROOT / "userland/capsule_installer/Cargo.toml").read_text())

    def test_only_the_switch_turns_it_on_and_only_for_selftest(self):
        self.assertFalse(cli.parser("x").parse_args([]).stage)
        self.assertTrue(cli.parser("x").parse_args(["--stage"]).stage)
        tool = (ROOT / "tools/nonos-dev-image").read_text()
        self.assertEqual(tool.count("stage_lane()"), 1)
        self.assertIn('if a.stage and a.profile != "selftest":', tool)

    def test_the_stage_seal_never_writes_the_selftest_image(self):
        self.assertNotEqual(features.STAGE_OUT, kernel_fit.RELEASE)
        with mock.patch.object(kernel_fit.paths, "sh") as run, mock.patch.object(kernel_fit, "check"):
            kernel_fit.sealed("selftest-dev", "/k", (), features.STAGE_OUT)
            kernel_fit.sealed("selftest-dev", "/k")
        stage, plain = (c.args for c in run.call_args_list)
        self.assertEqual(stage[stage.index("--out") + 1], features.STAGE_OUT)
        self.assertNotIn("--out", plain)
        tool = (ROOT / "tools/nonos-dev-image").read_text()
        self.assertIn("out = features.STAGE_OUT if a.stage else kernel_fit.RELEASE", tool)
        self.assertIn("a.toolchain, out)", tool)

if __name__ == "__main__":
    unittest.main()
