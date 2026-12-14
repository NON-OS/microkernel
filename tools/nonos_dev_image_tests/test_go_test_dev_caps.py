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

"""go-test, a third holder of LocalSign (ADR 0006, G3 of the go run page),
on a development image alone: its Capsule.mk carries LocalSign and
ProcessSpawn in CAPSULE_DEV_OPTIONAL_CAPS alone and is CAPSULE_DEV_ONLY, its
entry asks them through tool_start_caps under nonos-dev-attest, its pack of
named images is in the kernel only under nonos-dev-attest and
nonos-capsule-go-test, and the checks of the release lists refuse it: in a
release profile, with the bits in a release row or in its required caps."""

import json
import re
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

import cap_audit_local_sign  # noqa: E402
import check_tool_start_caps  # noqa: E402
from release_trust_lists import development_only  # noqa: E402
from tool_entries import BITS, entries, load, mk_fields  # noqa: E402

MK = "userland/capsule_go_test/Capsule.mk"
GATE = 'all(feature = "nonos-dev-attest", feature = "nonos-capsule-go-test")'
LB = ROOT / "src/security/local_build"


def flat(text):
    return re.sub(r"\s+", " ", text)


def row(path, slug):
    return next(r for r in json.loads((ROOT / path).read_text()) if r["slug"] == slug)


def go_row(text, old, new):
    """The release catalogue with one field of the go-test row changed."""
    rows = json.loads(text)
    next(r for r in rows if r["slug"] == "go-test")[old] = new
    return json.dumps(rows, indent=1)


class GoTestDevCaps(unittest.TestCase):
    def test_the_capsule_is_dev_only_and_holds_the_pair_for_a_development_seal_alone(self):
        text = (ROOT / MK).read_text()
        self.assertRegex(text, r"(?m)^CAPSULE_DEV_ONLY\s*:= 1$")
        fields = mk_fields(text)
        self.assertEqual(fields["CAPSULE_DEV_OPTIONAL_CAPS"], BITS)
        for key in ("CAPSULE_REQUIRED_CAPS", "CAPSULE_OPTIONAL_CAPS", "CAPSULE_CAPS_CEILING"):
            self.assertEqual(fields[key] & BITS, 0, key)
        self.assertIn("service:5270:tool.go-test", text)
        self.assertIn("reply:5271:endpoint.tool.go-test.reply", text)

    def test_the_catalogues_keep_the_pair_to_the_development_set(self):
        r = row("tools/nix/capsules.json", "go-test")
        self.assertTrue(r["dev_only"])
        for field in ("required_caps", "optional_caps", "caps_ceiling"):
            self.assertEqual(int(r[field], 16) & BITS, 0, field)
        self.assertEqual(int(row("tools/nix/capsules-dev.json", "go-test")["dev_optional_caps"], 16), BITS)

    def test_the_entry_asks_tool_start_caps_under_its_gate(self):
        found = [(cfg, caps) for _, name, cfg, caps in entries(load(ROOT)) if name == "tool.go-test"]
        self.assertEqual(len(found), 1)
        cfg, caps = found[0]
        self.assertIn('feature = "nonos-dev-attest"', cfg)
        self.assertIn('feature = "nonos-capsule-go-test"', cfg)
        self.assertIn("tool_start_caps()", caps)

    def test_the_pack_is_in_the_kernel_under_both_features_alone(self):
        pack = flat((LB / "named_pack.rs").read_text())
        self.assertIn(f"#[cfg({GATE})] pub const PACKS: &[Pack] = &[super::named_go::PACK];", pack)
        self.assertIn(f"#[cfg(not({GATE}))] pub const PACKS: &[Pack] = &[];", pack)
        self.assertEqual(pack.count("pub const PACKS"), 2)
        self.assertIn(f"#[cfg({GATE})] mod named_go;", flat((LB / "mod.rs").read_text()))
        self.assertEqual(flat((LB / "mod.rs").read_text()).count("mod named_go;"), 1)

    def test_the_real_tree_passes_the_release_checks(self):
        tree = load(ROOT)
        self.assertEqual(check_tool_start_caps.problems(tree), [])
        self.assertIn("registered tool tool.go-test: src/userspace/tool_capsules/start_caps.rs",
                      cap_audit_local_sign.holders(cap_audit_local_sign.read(ROOT)))

    def test_a_release_profile_that_ships_it_is_refused(self):
        rows = json.loads((ROOT / "tools/nix/capsules.json").read_text())
        self.assertEqual(len(development_only(rows, ["go-test", "grex"])), 1)
        self.assertEqual(development_only(rows, ["grex"]), [])

    def test_the_pair_in_a_release_row_is_refused(self):
        path = "tools/nix/capsules.json"
        tree, audit = load(ROOT), cap_audit_local_sign.read(ROOT)
        for field in ("required_caps", "optional_caps", "caps_ceiling"):
            planted = go_row(tree[path], field, hex(BITS | 0x59))
            self.assertTrue(check_tool_start_caps.problems({**tree, path: planted}), field)
            found = cap_audit_local_sign.holders({**audit, path: planted})
            self.assertIn("!capsules.json: go-test carries LocalSign", found, field)

    def test_the_pair_in_its_required_caps_is_refused(self):
        tree = load(ROOT)
        req = "CAPSULE_REQUIRED_CAPS      := 0x"
        planted = tree[MK].replace(req + "59", req + "100200000059")
        self.assertNotEqual(planted, tree[MK])
        found = check_tool_start_caps.problems({**tree, MK: planted})
        self.assertIn(f"{MK}: CAPSULE_REQUIRED_CAPS carries LocalSign or ProcessSpawn", found)


if __name__ == "__main__":
    unittest.main()
