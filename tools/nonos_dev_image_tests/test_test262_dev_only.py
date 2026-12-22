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
"""test262 is a development tool: its kernel registry entry and its
baked_apps name are compiled only with nonos-dev-attest and
nonos-capsule-test262, no release image enables either, config.nix refuses
nonos-capsule-test262 outside the development loader, and the capsule is
dev_only, so no release seal signs it and no release build names its
signed artifacts."""

import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
GATE = '#[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-test262"))]'
APPS = ROOT / "src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/baked_apps.rs"


def gate_before(text, at):
    gate = text.rfind("#[cfg(", 0, at)
    return text[gate:text.index("\n", gate)].strip()


class Test262IsDevelopmentOnly(unittest.TestCase):
    def test_the_registry_entry_is_gated_on_both_features(self):
        text = (ROOT / "src/userspace/tool_capsules/dev_tools.rs").read_text()
        self.assertEqual(gate_before(text, text.index('"tool.test262"')), GATE)
        entries = re.findall(r'tool_capsule!\(\s*"tool\.test262"', text)
        self.assertEqual(len(entries), 1, "one entry, the gated one")

    def test_baked_apps_names_it_only_under_the_same_gate(self):
        text = APPS.read_text()
        at = text.index('("tool.test262"')
        self.assertGreater(at, text.index("];"), "not in APPS, which every kernel names")
        self.assertEqual(gate_before(text, at), GATE)
        self.assertEqual(text.count('"tool.test262"'), 1)

    def test_no_release_image_enables_it(self):
        profiles = json.loads((ROOT / "tools/nix/profiles.json").read_text())
        for name, p in profiles.items():
            for label, img in (("", p["image"]), ("-dev", p["dev"])):
                if img["release"]:
                    on = {"nonos-capsule-test262", "nonos-dev-attest"} & set(img["enabled"])
                    self.assertEqual(on, set(), f"{name}{label}")

    def test_config_refuses_it_outside_the_development_loader(self):
        text = (ROOT / "tools/nix/config.nix").read_text()
        self.assertRegex(text, r'elem "nonos-capsule-test262" enabled\) \|\| loader == "dev-qemu"')

    def test_the_capsule_is_dev_only(self):
        rows = json.loads((ROOT / "tools/nix/capsules.json").read_text())
        row = next(e for e in rows if e["slug"] == "test262")
        self.assertTrue(row["dev_only"])
        self.assertEqual(row["feature"], "nonos-capsule-test262")
        mk = (ROOT / "userland/capsule_test262/Capsule.mk").read_text()
        self.assertTrue(re.search(r"(?m)^CAPSULE_DEV_ONLY\s*:=\s*1$", mk))


if __name__ == "__main__":
    unittest.main()
