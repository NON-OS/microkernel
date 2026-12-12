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
"""The wasm spec tests go into the store of a development image only when
nonos.toml [store] asks for wasm_spec: the driver, wasm, each from the
capsule set output, and the bundle of the suite from the output of the wasm beside its
binary; a release seal that asks for them is refused outright. spawn_proof
starts the driver only when its ELF is in the store, and the run is a lane
the preflight checks."""

import os
import sys
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_preflight import lanes  # noqa: E402
from nonos_seal import capsules, media, store as image_store  # noqa: E402

CATALOGUE = [{"dir": "userland/capsule_wasm_spec", "target": "x86_64-nonos-user", "bin": "wasm_spec",
              "slug": "wasm-spec"},
             {"dir": "userland/capsule_wasm", "target": "x86_64-nonos-user", "bin": "wasm", "slug": "wasm"}]
# The dev_only capsules the image of the case carries (ADR 0007).
SCOPE = {"attack", "echo", "sh", "shield-vectors", "wasm-spec", "wasm"}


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


class WasmSpecInStore(unittest.TestCase):
    def test_only_a_development_image_that_asks_carries_it(self):
        base = {"linux": False, "media": False}
        asked = paths({**base, "wasm_spec": True}, True)
        self.assertEqual(asked["/capsules/wasm_spec.elf"], "/caps/wasm-spec/wasm_spec")
        self.assertEqual(asked["/capsules/wasm.elf"], "/caps/wasm/wasm")
        self.assertEqual(asked["/usr/share/wasm-spec/core.bundle"], "/caps/wasm/share/wasm-spec/core.bundle")
        for name in ("wasm_spec", "wasm"):
            for ext in ("nonos_id_cert.bin", "manifest.bin", "zk_trailer.bin"):
                self.assertIn(f"/capsules/{name}.{ext}", asked)
        for development in (True, False):
            self.assertNotIn("/usr/share/wasm-spec/core.bundle", paths(base, development))

    def test_a_release_that_asks_for_it_is_refused(self):
        with self.assertRaisesRegex(SystemExit, "development images only"):
            paths({"linux": False, "media": False, "wasm_spec": True}, False)

    def test_the_driver_reads_the_path_the_store_carries(self):
        main = (ROOT / "userland/capsule_wasm_spec/src/main.rs").read_text()
        self.assertIn('const BUNDLE: &str = "/usr/share/wasm-spec/core.bundle";', main)
        hook = (ROOT / "userland/capsule_spawn_proof/src/wasm_spec.rs").read_text()
        self.assertIn('metadata("/capsules/wasm_spec.elf")', hook)
        self.assertIn('Command::new("wasm_spec")', hook)

    def test_its_lane_asks_for_what_it_runs(self):
        lane = next(l for l in lanes.LANES if l[0] == "wasm-spec")
        self.assertEqual(lane[1], "userland/capsule_wasm_spec/run.sh")
        self.assertIn("wasm_spec", lane[4])
        self.assertIn("/usr/share/wasm-spec/core.bundle", lane[6])


if __name__ == "__main__":
    unittest.main()
