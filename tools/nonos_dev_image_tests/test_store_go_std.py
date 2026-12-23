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
"""The seal carries go-std batches past the first only on a development
image with the go-std capsule, each a variant of go-std at
/capsules/go-std-K.*; one batch, the default of every profile, adds
nothing, and a setting the parse refuses stops the seal."""

import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import capsules, go_std  # noqa: E402

ENTRY = {"slug": "go-std", "cert": "nonos-data/trust/capsules/go-std.nonos_id_cert.bin"}


class GoStdBatches(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.built = []
        for patch in (mock.patch.object(go_std, "BATCHES", str(ROOT / go_std.BATCHES)),
                      mock.patch.object(capsules, "DEVELOPMENT", True),
                      mock.patch.object(capsules, "VARIANTS", []),
                      mock.patch.object(capsules, "catalogue", return_value=[ENTRY])):
            patch.start()
            self.addCleanup(patch.stop)

    def nix_build(self, step, attr):
        self.built.append(attr)
        out = Path(self.dir.name) / attr
        (out / "bin").mkdir(parents=True)
        (out / "bin" / "go-std").write_bytes(b"\x7fELF" + bytes(96))
        return str(out)

    def prepare(self, value, release=False, enabled=("nonos-capsule-go-std",), first=None):
        cfg = {"store": {"go_std": value}, "release": release, "enabled": list(enabled)}
        name = f"nonos-upstream-go-std-{first if first is not None else go_std.named(value)[0]}"
        return go_std.prepare(None, cfg, self.dir.name, self.nix_build, lambda step, attr: name)

    def test_one_batch_adds_nothing_even_on_a_release_without_the_feature(self):
        self.assertEqual(self.prepare(1, release=True, enabled=()), [])
        self.assertEqual(self.built, [])

    def test_further_batches_are_variants_of_go_std_in_the_store(self):
        entries = self.prepare([5, 2, 3])
        self.assertEqual(self.built, ["go-std-batch-3", "go-std-batch-5"])
        paths = dict(e.split("=", 1) for e in entries[1::2])
        self.assertTrue(paths["/capsules/go-std-3.elf"].endswith("go-std-batch-3/bin/go-std"))
        self.assertEqual(paths["/capsules/go-std-5.nonos_id_cert.bin"], ENTRY["cert"])
        self.assertIn("/capsules/go-std-5.manifest.bin", paths)
        self.assertIn("/capsules/go-std-5.zk_trailer.bin", paths)
        self.assertNotIn("/capsules/go-std-2.elf", paths)
        self.assertEqual([v.slug for v in capsules.VARIANTS], ["go-std", "go-std"])

    def test_several_batches_are_refused_on_a_release(self):
        with self.assertRaisesRegex(SystemExit, "development images only"):
            self.prepare("2-3", release=True)

    def test_several_batches_are_refused_on_a_development_seal_marked_release(self):
        with mock.patch.object(capsules, "DEVELOPMENT", False), \
                self.assertRaisesRegex(SystemExit, "development images only"):
            self.prepare("2-3")

    def test_several_batches_need_the_go_std_capsule(self):
        with self.assertRaisesRegex(SystemExit, "needs the nonos-capsule-go-std feature"):
            self.prepare("2-3", enabled=())

    def test_a_kernel_tool_of_another_batch_stops_the_seal(self):
        with self.assertRaisesRegex(SystemExit, "not batch 2, the first go_std names"):
            self.prepare("2-3", first=1)
        self.assertEqual(self.built, [])

    def test_a_setting_the_parse_refuses_stops_the_seal(self):
        for value, why in ((99, "batch 99 is not one of 1 to"), ([4, 4], "named twice"), ([], "names no batch")):
            with self.subTest(value=value), self.assertRaisesRegex(SystemExit, why):
                go_std.prepare(None, {"store": {"go_std": value}, "release": False, "enabled": []},
                               self.dir.name, self.nix_build, lambda step, attr: "")


if __name__ == "__main__":
    unittest.main()
