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
"""Each licence of the bill against deny.toml's allow list: an OR needs one
allowed side, an AND every part, a WITH exception counts as one id, and an
expression that does not parse is refused, never read as allowed."""

import json
import unittest
from pathlib import Path

from nonos_sbom import allowed

ROOT = Path(__file__).resolve().parents[2]

ALLOW = {"MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "ISC"}


class AllowedTests(unittest.TestCase):
    def test_one_allowed_side_of_an_or_is_enough(self):
        self.assertTrue(allowed.allowed("MIT OR GPL-3.0-only", ALLOW))

    def test_every_part_of_an_and_must_be_allowed(self):
        self.assertTrue(allowed.allowed("Apache-2.0 AND ISC", ALLOW))
        self.assertFalse(allowed.allowed("(MIT OR Apache-2.0) AND OFL-1.1", ALLOW))

    def test_the_slash_form_reads_as_or(self):
        self.assertTrue(allowed.allowed("MIT/Apache-2.0", ALLOW))

    def test_an_exception_counts_with_its_licence(self):
        self.assertTrue(allowed.allowed("Apache-2.0 WITH LLVM-exception", ALLOW))
        self.assertFalse(allowed.allowed("GPL-2.0-only WITH Classpath-exception-2.0", ALLOW))

    def test_a_broken_expression_is_refused(self):
        for bad in ("MIT OR", "(MIT", "MIT Apache-2.0", "AND MIT"):
            with self.assertRaises(allowed.ExprError):
                allowed.allowed(bad, ALLOW)

    def test_the_bill_names_each_refused_crate(self):
        bom = {"components": [
            {"name": "a", "version": "1", "licenses": [{"expression": "MIT"}]},
            {"name": "b", "version": "2", "licenses": [{"expression": "MPL-2.0"}]},
            {"name": "c", "version": "3", "licenses": [{"license": {"name": "LicenseRef-undeclared"}}]},
            {"name": "nixpkgs", "version": "x"}]}
        self.assertEqual(allowed.refused(bom, ALLOW), ["b 2: MPL-2.0", "c 3: LicenseRef-undeclared"])


    def bill(self, *parts):
        return {"components": [{"name": n, "version": "1", "type": t, "licenses": [{"expression": e}]}
                               for n, t, e in parts]}

    def test_a_part_beside_passes_only_under_the_licence_written_for_it(self):
        beside = [{"name": "nano", "type": "library", "licence": "GPL-3.0-or-later"},
                  {"name": "zig-*", "type": "application", "licence": "MIT AND LGPL-2.1-or-later"}]
        used = set()
        self.assertEqual(allowed.refused(self.bill(("nano", "library", "GPL-3.0-or-later"),
                                                   ("zig-x86_64-linux", "application", "MIT AND LGPL-2.1-or-later")),
                                         ALLOW, beside, used), [])
        self.assertEqual(used, {id(e) for e in beside})
        changed = allowed.refused(self.bill(("nano", "library", "GPL-2.0-only")), ALLOW, beside)
        self.assertEqual(len(changed), 1)
        self.assertIn("beside.json names it under GPL-3.0-or-later", changed[0])
        self.assertEqual(allowed.refused(self.bill(("make", "library", "GPL-3.0-or-later")), ALLOW, beside),
                         ["make 1: GPL-3.0-or-later"], "a part not named is refused")
        self.assertEqual(allowed.refused(self.bill(("nano", "application", "GPL-3.0-or-later")), ALLOW, beside),
                         ["nano 1: GPL-3.0-or-later"], "the type is part of the name")

    def test_beside_holds_each_entry_to_what_the_image_carries(self):
        store = {"linux": [{"path": "/linux/usr/share/licenses/nano/COPYING"},
                           {"path": "/linux/usr/share/licenses/nano/SOURCE"}]}
        firmware = {"files": [{"path": "LICENSES/LICENCE.mediatek"}]}
        good = {"name": "nano", "type": "library", "kind": "program", "why": "a program of its own",
                "ships": "/linux/usr/bin/nano", "text": ["/linux/usr/share/licenses/nano/COPYING"],
                "source": "/linux/usr/share/licenses/nano/SOURCE"}
        fw = {"name": "fw", "type": "firmware", "kind": "firmware", "why": "runs on the card", "ships": "EFI",
              "text": ["EFI/nonos/firmware/mediatek/LICENCE.mediatek"], "source": ""}
        tool = {"name": "zig-*", "type": "application", "kind": "build tool", "why": "the build machine's",
                "ships": "", "text": [], "source": ""}
        every = {id(good), id(fw), id(tool)}
        self.assertEqual(allowed.beside_problems([good, fw, tool], store, firmware, every), [])
        bad = [
            dict(good, text=["/linux/usr/share/licenses/nano/GONE"]),
            dict(good, source="/linux/usr/share/licenses/nano/NONE"),
            dict(good, why=" "),
            dict(good, kind="library"),
            dict(good, text=[]),
            dict(tool, text=["/linux/usr/share/licenses/nano/COPYING"]),
            dict(tool, ships="/linux/usr/bin/zig"),
        ]
        for e in bad:
            self.assertNotEqual(allowed.beside_problems([e], store, firmware, {id(e)}), [], e)
        self.assertNotEqual(allowed.beside_problems([good], store, firmware, set()), [], "an entry nothing needs")

    def test_the_tree_beside_list_names_only_what_the_image_carries(self):
        beside = json.loads((ROOT / "tools/nonos_sbom/beside.json").read_text())["parts"]
        store = json.loads((ROOT / "tools/nix/store.json").read_text())
        firmware = json.loads((ROOT / "tools/nix/firmware.json").read_text())
        self.assertEqual(allowed.beside_problems(beside, store, firmware, {id(e) for e in beside}), [])
        names = {(e["name"], e["type"]) for e in beside}
        self.assertEqual(len(names), len(beside), "each part named once")
        self.assertIn(("readline", "library"), names)


if __name__ == "__main__":
    unittest.main()
