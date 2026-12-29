# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The packs of the test runners in NONOS-TOOLS (tools/nonos_seal/test_region.py):
a store entry under /toolchains/<name>/<file> leaves the store and becomes
the bundle <name> holding <file>, packed to its budget from the built pack;
the region is laid only against the records the kernel baked and read back
from the image against them; a malformed region path, a pack named twice
or one not built stops the seal, as does a kernel that names no records."""

import os
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))

from nonos_seal import test_region, toolchains  # noqa: E402


class Step:
    def __init__(self):
        self.commands = []

    def run(self, *cmd, capture=False, **_):
        self.commands.append(cmd)
        if cmd[1] == "budget":
            return {"r-test": "33554432", "java-test": "25165824"}[cmd[2]]
        if cmd[1] == "pack":
            Path(cmd[4]).write_bytes(b"bundle")
        return "first 8\nlast 9" if cmd[1] == "stick" else None


class Tools:
    toolchain = "/bin/nonos_toolchain"


def words(*pairs):
    return [w for pair in pairs for w in ("--entry", pair)]


class Region(unittest.TestCase):
    def test_a_toolchains_entry_leaves_the_store_for_the_region(self):
        store, region = test_region.split(words("/a=/f/a", "/toolchains/r-test/r-test.pack=/c/r.pack",
                                                "/Wallpapers/w=/f/w"))
        self.assertEqual(store, words("/a=/f/a", "/Wallpapers/w=/f/w"))
        self.assertEqual(region, [("r-test", "r-test.pack", "/c/r.pack")])

    def test_a_store_without_one_lays_no_region(self):
        store, region = test_region.split(words("/a=/f/a", "/toolchainsx/b=/f/b"))
        self.assertEqual((store, region), (words("/a=/f/a", "/toolchainsx/b=/f/b"), []))
        self.assertEqual(test_region.pack(Step(), Tools, [], "/w"), [])

    def test_a_region_path_of_another_shape_stops_the_seal(self):
        for path in ("/toolchains/r-test", "/toolchains/r-test/a/b", "/toolchains//a", "/toolchains/r-test/",
                     "/toolchains/../a", "/toolchains/a/.."):
            with self.subTest(path=path), self.assertRaises(SystemExit):
                test_region.split(words(f"{path}=/f"))

    def test_a_bundle_named_twice_stops_the_seal(self):
        with self.assertRaisesRegex(SystemExit, "named twice"):
            test_region.split(words("/toolchains/r/a=/f/a", "/toolchains/r/b=/f/b"))

    def test_each_pack_is_packed_alone_to_its_budget(self):
        with tempfile.TemporaryDirectory() as d:
            src = os.path.join(d, "r.pack")
            Path(src).write_bytes(b"R" * 9)
            step = Step()
            got = test_region.pack(step, Tools, [("r-test", "r-test.pack", src)], d)
            out = os.path.join(d, "test-region")
            self.assertEqual(got, [os.path.join(out, "r-test.tc")])
            tree = os.path.join(out, "trees", "r-test")
            self.assertEqual(os.listdir(tree), ["r-test.pack"])
            self.assertEqual(Path(tree, "r-test.pack").read_bytes(), b"R" * 9)
            self.assertEqual(step.commands, [(Tools.toolchain, "budget", "r-test"),
                                             (Tools.toolchain, "pack", "r-test", tree, got[0], "33554432")])

    def test_a_pack_not_built_stops_the_seal(self):
        with tempfile.TemporaryDirectory() as d, self.assertRaisesRegex(SystemExit, "was not built"):
            test_region.pack(Step(), Tools, [("r-test", "r-test.pack", os.path.join(d, "none"))], d)

    def test_the_region_is_held_to_the_records_the_kernel_baked_and_read_back(self):
        with tempfile.TemporaryDirectory() as d:
            Path(d, test_region.KERNEL_RECORDS).write_bytes(b"K" * 80)
            records = test_region.records(d)
            step = Step()
            self.assertEqual(toolchains.stick(step, Tools, "/img", ["/w/r-test.tc"], records), (8, 9))
            self.assertEqual([c[1:] for c in step.commands],
                             [("stick", "/img", records, "/w/r-test.tc"), ("check", "/img", records)])

    def test_a_kernel_that_names_no_records_lays_no_region(self):
        with tempfile.TemporaryDirectory() as d, self.assertRaisesRegex(SystemExit, "no toolchain-records.bin"):
            test_region.records(d)

    def test_the_seal_lays_the_packs_and_the_named_toolchains_together(self):
        seal = (HERE.parent / "nonos_seal/__main__.py").read_text()
        self.assertIn("entries, tools, packs + bundles,", seal)
        nix = (HERE.parent / "nix/image.nix").read_text()
        self.assertRegex(nix, r"join \$out/records\.bin region\.bin \$\{src\.root \+ "
                              r'"/nonos-data/toolchains/records\.bin"\}')


if __name__ == "__main__":
    unittest.main()
