# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The toolchains of a seal (tools/nonos_seal/toolchains.py): the trees it is
given, the records it holds to those the kernel bakes, the region it asks
the packer to lay, and the imports of the live plan it refuses."""

import os
import struct
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_seal import toolchains  # noqa: E402


class FakeStep:
    """The packer as the seal runs it: each command kept, the files it would write written."""

    def __init__(self, records=b"R" * 80):
        self.commands, self.records = [], records

    def run(self, *cmd, capture=False, **_):
        self.commands.append(cmd)
        verb = cmd[1]
        if verb == "budget":
            return "16777216"
        if verb == "pack":
            Path(cmd[4]).write_bytes(b"bundle " + cmd[2].encode())
        if verb == "records":
            Path(cmd[2]).write_bytes(self.records)
        return "first 786432\nlast 787055" if verb == "stick" else None


class Tools:
    toolchain = "/work/bin/nonos_toolchain"


class Toolchains(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.mkdtemp()
        self.records = os.path.join(self.dir, "records.bin")
        self.was, toolchains.RECORDS = toolchains.RECORDS, self.records

    def tearDown(self):
        toolchains.RECORDS = self.was

    def test_specs_take_trees_and_pack_parts_first(self):
        got = toolchains.specs(["rust=/work/rust,llvm", "llvm=/work/llvm"])
        self.assertEqual(got, [("llvm", "/work/llvm", []), ("rust", "/work/rust", ["llvm"])])

    def test_specs_refuse_what_names_no_tree_or_toolchain(self):
        for given in (["rust"], ["=/work/rust"], ["rust="], ["rust=/a", "rust=/b"], ["rust=/a,llvm"],
                      ["rust=/a,rust"], ["rust=/a,llvm", "llvm=/b,go", "go=/c"]):
            with self.subTest(given=given), self.assertRaises(SystemExit):
                toolchains.specs(given)

    def test_no_toolchain_packs_nothing_and_lays_no_region(self):
        step = FakeStep()
        self.assertEqual(toolchains.pack(step, Tools, [], self.dir), [])
        self.assertIsNone(toolchains.stick(step, Tools, "/work/nonos.img", []))
        self.assertEqual(step.commands, [])

    def test_no_toolchain_with_baked_records_stops_the_seal(self):
        Path(self.records).write_bytes(b"R" * 80)
        with self.assertRaises(SystemExit) as stop:
            toolchains.pack(FakeStep(), Tools, [], self.dir)
        self.assertIn("names 1 bundles", str(stop.exception))

    def test_bundles_are_packed_to_the_kept_budget_with_their_parts(self):
        Path(self.records).write_bytes(b"R" * 80)
        step = FakeStep()
        got = toolchains.pack(step, Tools, ["rust=/work/rust,llvm", "llvm=/work/llvm"], self.dir)
        out = os.path.join(self.dir, "toolchains")
        self.assertEqual(got, [os.path.join(out, "llvm.tc"), os.path.join(out, "rust.tc")])
        packs = [c for c in step.commands if c[1] == "pack"]
        self.assertEqual(packs[1][2:], ("rust", "/work/rust", got[1], "16777216", "--part", got[0]))

    def test_records_that_differ_from_the_kernel_stop_the_seal(self):
        for kernel in (b"", b"K" * 80, b"R" * 160):
            with self.subTest(kernel=kernel):
                Path(self.records).write_bytes(kernel)
                with self.assertRaises(SystemExit) as stop:
                    toolchains.pack(FakeStep(), Tools, ["rust=/work/rust"], self.dir)
                self.assertIn("differ from", str(stop.exception))

    def test_stick_names_the_extent_the_packer_laid(self):
        step = FakeStep()
        got = toolchains.stick(step, Tools, "/work/nonos.img", ["/work/rust.tc"])
        self.assertEqual(got, (786432, 787055))
        self.assertEqual(step.commands, [(Tools.toolchain, "stick", "/work/nonos.img", self.records,
                                          "/work/rust.tc"),
                                         (Tools.toolchain, "check", "/work/nonos.img", self.records)])

    def test_stick_holds_the_region_to_the_records_it_is_given_and_reads_it_back(self):
        step = FakeStep()
        toolchains.stick(step, Tools, "/work/nonos.img", ["/work/r-test.tc"], "/kernel/toolchain-records.bin")
        self.assertEqual([c[1:] for c in step.commands],
                         [("stick", "/work/nonos.img", "/kernel/toolchain-records.bin", "/work/r-test.tc"),
                          ("check", "/work/nonos.img", "/kernel/toolchain-records.bin")])

    def plan(self, *imports):
        img = os.path.join(self.dir, "img")
        plan = b"NONOSDP1" + struct.pack("<3Q", 0, 0, len(imports))
        plan += b"".join(struct.pack("<2Q", lba, size) for lba, size in imports)
        with open(img, "wb") as f:
            f.seek(toolchains.PLAN_LBA * 512)
            f.write(plan.ljust(512, b"\0"))
        return img

    def test_import_meeting_the_region_stops_the_seal(self):
        for lba, size in ((786000, 512 * 433), (787055, 1), (786432, 10)):
            with self.subTest(lba=lba), self.assertRaises(SystemExit):
                toolchains.refuse_meeting(self.plan((900000, 1), (lba, size)), (786432, 787055))

    def test_import_beside_the_region_or_no_region_passes(self):
        img = self.plan((787056, 1 << 20), (786000, 512 * 432))
        toolchains.refuse_meeting(img, (786432, 787055))
        toolchains.refuse_meeting(img, None)


if __name__ == "__main__":
    unittest.main()
