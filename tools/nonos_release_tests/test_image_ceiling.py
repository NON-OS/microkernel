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

"""The seal regenerates the image capability ceiling (NKA-2026-023): the
ceiling the catalogue asks for is made in memory and compared byte for byte
with the committed file. A release seal stops on any difference, naming each
capability and the capsules that declare it; a development seal says so and
goes on; the same bytes pass. The preflight of the seal runs the check before
it reads a key. Nothing is written: the catalogue and the file are made in a
temporary directory for each test."""

import contextlib
import io
import json
import os
import shutil
import struct
import sys
import tempfile
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
TOOLS = os.path.dirname(HERE)
ROOT = os.path.dirname(TOOLS)
sys.path.insert(0, TOOLS)

from nonos_seal import ceiling  # noqa: E402
from nonos_seal import preflight as seal  # noqa: E402

CATALOGUE = [{"slug": "input-router", "caps_ceiling": "0x1000000018"},
             {"slug": "net-raw", "caps_ceiling": "0xc00000000018"},
             {"slug": "lab-probe", "caps_ceiling": "0x400000000000"}]
CAPS = "    Admin = 1 << 9,\n    InputConsumer = 1 << 36,\n    RawNetInject = 1 << 46,\n    RawNetCapture = 1 << 47,\n"
UNION = 0xc01000000018


class Ceiling(unittest.TestCase):
    def tree(self, value):
        root = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, root)
        for rel, data in ((ceiling.FILE, value), (ceiling.CATALOGUE, json.dumps(CATALOGUE).encode()),
                          (ceiling.CAPS, CAPS.encode())):
            os.makedirs(os.path.dirname(os.path.join(root, rel)), exist_ok=True)
            with open(os.path.join(root, rel), "wb") as f:
                f.write(data)
        return root

    def test_the_regenerated_ceiling_is_the_union_of_the_catalogue(self):
        self.assertEqual(ceiling.regenerate(CATALOGUE), struct.pack("<Q", UNION))
        self.assertEqual(ceiling.differences(struct.pack("<Q", UNION), CATALOGUE, {}), [])

    def test_a_difference_names_each_capability_and_its_capsules(self):
        old = struct.pack("<Q", (UNION & ~(1 << 46)) | 1 << 9)
        found = ceiling.differences(old, CATALOGUE, ceiling.names(CAPS))
        self.assertIn(old.hex(), found[0])
        self.assertIn(struct.pack("<Q", UNION).hex(), found[0])
        self.assertEqual(found[1:], ["admits Admin (bit 9), which no capsule declares",
                                     "refuses RawNetInject (bit 46), which these capsules declare: net-raw lab-probe"])
        self.assertIn("not 8", ceiling.differences(b"\x18" * 4, CATALOGUE, {})[-1])

    def test_a_release_seal_stops_on_a_disagreeing_ceiling(self):
        root = self.tree(struct.pack("<Q", UNION & ~(1 << 36)))
        with open(os.path.join(root, ceiling.FILE), "rb") as f:
            before = f.read()
        with self.assertRaises(SystemExit) as e:
            ceiling.require(True, root)
        self.assertIn("refuses InputConsumer (bit 36), which these capsules declare: input-router", str(e.exception))
        with contextlib.redirect_stdout(io.StringIO()) as out:
            ceiling.require(False, root)
        self.assertIn("a release seal refuses it", out.getvalue())
        with open(os.path.join(root, ceiling.FILE), "rb") as f:
            self.assertEqual(f.read(), before)

    def test_a_release_seal_takes_the_regenerated_bytes(self):
        with contextlib.redirect_stdout(io.StringIO()):
            ceiling.require(True, self.tree(struct.pack("<Q", UNION)))

    def test_the_preflight_of_the_seal_runs_it_before_any_key(self):
        order = []
        clean = mock.Mock(stdout="")
        with mock.patch.dict(os.environ, {"NONOS_HOST_TOOLS": "/nonexistent"}), \
                mock.patch.object(seal.os.path, "isfile", return_value=True), \
                mock.patch.object(seal.subprocess, "run", return_value=clean), \
                mock.patch.object(seal.ceiling, "require", side_effect=lambda r: order.append(("ceiling", r))), \
                mock.patch.object(seal.keys, "guard", side_effect=lambda r: order.append(("keys", r))):
            seal.preflight(True)
        self.assertEqual(order, [("ceiling", True), ("keys", True)])

    def test_the_committed_ceiling_is_held_by_the_check_or_the_baseline(self):
        found = ceiling.differences(*ceiling.load(ROOT))
        with open(os.path.join(ROOT, "scripts/baselines/image-ceiling.txt")) as f:
            named = [l for l in f.read().splitlines() if l.strip() and not l.startswith("#")]
        # The baseline names the problems until the release seal writes the
        # regenerated bytes; then both are empty together.
        self.assertEqual(bool(found), bool(named), found)


if __name__ == "__main__":
    unittest.main()
