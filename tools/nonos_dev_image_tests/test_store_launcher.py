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
"""The store carries what spawn_proof reads of itself, in the image whose
kernel starts it. spawn_proof waits for its own image before any check and
starts no suite until it answers, and Command of std reads the certificate,
manifest and trailer beside it for each copy of itself it starts. The image
userland/capsule_std_tests/run.sh builds (std_tests in the store, the kernel
built with nonos-capsule-spawn-proof) packs all four, taken from the output of
the capsule set; an image whose kernel does not start it packs none; a release
seal refuses the feature; and the two lanes that start it ask for its files."""

import json
import os
import re
import sys
import tomllib
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_preflight import lanes, profiles, store_groups as groups  # noqa: E402
from nonos_seal import capsules, media, store as image_store  # noqa: E402

FEATURE = "nonos-capsule-spawn-proof"
LAUNCHER = ROOT / "userland/capsule_spawn_proof/src/parent/run.rs"
COMMAND = ROOT / "toolchain/nonos-std/sys/process/nonos/program.rs"
RECIPE = ROOT / "userland/capsule_std_tests/run.sh"
CATALOGUE = [{"dir": f"userland/capsule_{b}", "target": "x86_64-nonos-user", "bin": b, "slug": b.replace("_", "-")}
             for b in ("spawn_proof", "std_tests")]
# What run.sh sets in [store] of nonos.toml before it builds.
RECIPE_STORE = {"linux": False, "media": False, "std_tests": True}
SCOPE = {"attack", "echo", "sh", "shield-vectors", "spawn-proof", "std-tests"}  # what it carries (ADR 0007)


def paths(store, development, enabled):
    was, cwd = (capsules.DEVELOPMENT, capsules.SCOPE), os.getcwd()
    capsules.DEVELOPMENT, capsules.SCOPE = development, SCOPE if development else None
    os.chdir(ROOT)
    try:
        with mock.patch.object(image_store, "zoneinfo_entries", return_value=[]):
            words = media.store_entries(store, "/caps", "/linux", CATALOGUE, enabled, "/out")
    finally:
        capsules.DEVELOPMENT, capsules.SCOPE = was
        os.chdir(cwd)
    return dict(w.split("=", 1) for w in words if w != "--entry")


def launcher_reads():
    """The store paths spawn_proof asks for of itself: its image, as its
    store wait names it, and the files Command of std reads of a signed program."""
    base = re.search(r'const BASE: &str = "([^"]+)";', LAUNCHER.read_text()).group(1)
    signed = re.findall(r'read\("(\.[a-z_.]+)"\)', COMMAND.read_text())
    return base, [base + ext for ext in dict.fromkeys(signed)]


class LauncherInStore(unittest.TestCase):
    def test_the_recipe_is_the_one_judged(self):
        recipe = RECIPE.read_text()
        self.assertIn(f"--with-feature {FEATURE}", recipe)
        for key, value in RECIPE_STORE.items():
            self.assertIn(f'("{key}", "{str(value).lower()}")', recipe)

    def test_the_image_of_the_recipe_carries_what_the_launcher_reads(self):
        base, reads = launcher_reads()
        self.assertEqual(base, "/capsules/spawn_proof")
        self.assertEqual(len(reads), 4)
        self.assertIn('format!("{BASE}.elf")', LAUNCHER.read_text(), "the store wait asks for the image")
        packed = paths(RECIPE_STORE, True, {FEATURE})
        self.assertIn("/capsules/std_tests.elf", packed)
        self.assertEqual([p for p in reads if p not in packed], [],
                         "spawn_proof never finds its image, fails its store check and starts no suite")
        self.assertEqual(packed[f"{base}.elf"], "/caps/spawn-proof/spawn_proof")
        self.assertEqual(sorted(reads), sorted(lanes.LAUNCHER))

    def test_an_image_whose_kernel_does_not_start_it_packs_none(self):
        _, reads = launcher_reads()
        for development in (True, False):
            self.assertEqual([p for p in reads if p in paths({"linux": False, "media": False}, development, set())], [])

    def test_a_release_with_the_feature_is_refused(self):
        with self.assertRaisesRegex(SystemExit, "development images only"):
            paths({"linux": False, "media": False}, False, {FEATURE})

    def test_the_preflight_names_the_group_as_the_seal_does(self):
        self.assertEqual((groups.LAUNCHER_FEATURE, groups.LAUNCHER_GROUP),
                         (image_store.LAUNCHER_FEATURE, image_store.LAUNCHER_GROUP))
        self.assertEqual(groups.LAUNCHER_FEATURE, FEATURE)
        packs = lambda release, enabled: groups.LAUNCHER_GROUP in groups.packed({"release": release}, enabled)
        self.assertEqual([packs(False, {FEATURE}), packs(False, set()), packs(True, {FEATURE})], [True, False, False])

    def test_the_lanes_that_start_it_find_its_files_in_the_committed_store(self):
        read = lambda p: json.loads((ROOT / p).read_text())
        store_json, catalogue = read("tools/nix/store.json"), read("tools/nix/capsules.json")
        cargo = set(tomllib.loads((ROOT / "Cargo.toml").read_text())["features"])
        images = dict(profiles.images(profiles.load(ROOT)))
        starting = [l for l in lanes.LANES if FEATURE in l[3]]
        self.assertEqual([l[0] for l in starting], ["std", "stage", "wasm-spec"])
        for lane in starting:
            self.assertEqual([p for p in lanes.LAUNCHER if p not in lane[6]], [], lane[0])
        self.assertEqual(lanes.lanes(images, cargo, catalogue, store_json, starting), [])
        without = {g: e for g, e in store_json.items() if g != groups.LAUNCHER_GROUP}
        got = lanes.lanes(images, cargo, catalogue, without, starting)
        self.assertEqual(len(got), 3 * len(lanes.LAUNCHER))
        self.assertIn("lane std (userland/capsule_std_tests/run.sh): the store carries no "
                      "/capsules/spawn_proof.elf", got)


if __name__ == "__main__":
    unittest.main()
