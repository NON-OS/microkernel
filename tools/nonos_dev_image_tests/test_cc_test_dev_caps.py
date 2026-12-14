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

"""LocalSign and ProcessSpawn reach cc-test and rustc-test on a development
image alone (ADR 0006, the entry page of the plan): the release catalogue
neither requires, offers nor ceilings either bit for them, the development
set adds exactly those two, and the kernel asks them at the two registry
entries through tool_start_caps, the pair, in a module only a kernel with
nonos-dev-attest compiles. The mask of the install words still takes both from a tool
the kernel starts (src/security/local_build/sign_mask.rs)."""

import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
LOCAL_SIGN, PROCESS_SPAWN = 1 << 33, 1 << 44
TOOLS = ("cc-test", "rustc-test")
LISTS = ROOT / "src/userspace/tool_capsules"


def row(path, slug):
    return next(r for r in json.loads((ROOT / path).read_text()) if r["slug"] == slug)


def flat(text):
    return re.sub(r"\s+", " ", text)


class ToolDevCaps(unittest.TestCase):
    def test_a_release_catalogue_offers_them_neither(self):
        for slug in TOOLS:
            r = row("tools/nix/capsules.json", slug)
            self.assertTrue(r["dev_only"], slug)
            for field in ("required_caps", "optional_caps", "caps_ceiling"):
                self.assertEqual(int(r[field], 16) & (LOCAL_SIGN | PROCESS_SPAWN), 0, f"{slug} {field}")

    def test_the_development_set_adds_exactly_those_two(self):
        for slug in TOOLS:
            got = int(row("tools/nix/capsules-dev.json", slug)["dev_optional_caps"], 16)
            self.assertEqual(got, LOCAL_SIGN | PROCESS_SPAWN, slug)

    def test_tool_start_caps_is_the_pair_on_a_development_kernel_alone(self):
        text = flat((LISTS / "start_caps.rs").read_text())
        self.assertIn("const fn tool_start_caps() -> u64 { "
                      "Capability::LocalSign.bit() | Capability::ProcessSpawn.bit() }", text)
        gate = r'#\[cfg\(all\( feature = "nonos-dev-attest", any\( feature = "nonos-capsule-cc-test", ' \
               r'feature = "nonos-capsule-rustc-test", feature = "nonos-capsule-go-test" \) \)\)\] '
        self.assertRegex(flat((LISTS / "mod.rs").read_text()), gate + "mod start_caps;")
        self.assertRegex(flat((LISTS / "lang_tests.rs").read_text()), gate + "use super::start_caps::tool_start_caps;")

    def test_the_three_entries_ask_it_under_nonos_dev_attest_and_no_other_does(self):
        asked = []
        for path in sorted(LISTS.glob("*.rs")):
            text = flat(path.read_text())
            for m in re.finditer(r"(#\[cfg\([^\]]*\)\] )?tool_capsule!\( \"([^\"]+)\"([^;]*?)\), ", text):
                if "tool_start_caps()" in m.group(3):
                    asked.append(m.group(2))
                    self.assertIn('feature = "nonos-dev-attest"', m.group(1) or "", m.group(2))
        self.assertEqual(sorted(asked), ["tool.cc-test", "tool.go-test", "tool.rustc-test"])


if __name__ == "__main__":
    unittest.main()
