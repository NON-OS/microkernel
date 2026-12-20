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

"""Each make lane boots the image its build made and builds nothing more
inside the bound of its boot. The run targets re-enter the ESP pack, which
rebuilds the loader and attests the kernel again (mk/20-build.mk), so a
lane that boots one pays its build twice, the second time out of the boot
budget. These tests read the rules in mk/, so each fails on the tree that
put a build back under a boot target."""

import os
import re
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from nonos_selftest import boots  # noqa: E402

ROOT = Path(__file__).resolve().parent.parent.parent
# What a recipe line may not do: build, by a prerequisite or by make again.
BUILDS = re.compile(r"\$\(MAKE\)|\$\(call nonos_kernel_and_esp")


def rule(target):
    """(prerequisites, recipe lines) of `target` in mk/, or None."""
    for mk in sorted(ROOT.glob("mk/**/*.mk")):
        lines = mk.read_text().splitlines()
        for i, line in enumerate(lines):
            m = re.match(rf"^{re.escape(target)}:(?!=)(.*)$", line)
            if not m:
                continue
            recipe = []
            for body in lines[i + 1:]:
                if not body.startswith("\t"):
                    break
                recipe.append(body)
            return m.group(1).split("|")[0].split(), recipe
    return None


class BootTargets(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.plan = [b for b in boots.plan(None, d.name, "o") if b.cmd[0] == "make"]

    def test_every_make_lane_boots_a_target_apart_from_its_build(self):
        self.assertEqual(sorted(b.name for b in self.plan), ["attest", "linux"])
        for b in self.plan:
            self.assertNotEqual(b.cmd[2], b.build[2], b.name)

    def test_the_boot_target_builds_nothing(self):
        for b in self.plan:
            found = rule(b.cmd[2])
            self.assertIsNotNone(found, f"{b.cmd[2]} is not a rule in mk/")
            prereqs, recipe = found
            self.assertEqual(prereqs, [], f"{b.cmd[2]} has prerequisites {prereqs}")
            self.assertEqual([l for l in recipe if BUILDS.search(l)], [], b.cmd[2])
            self.assertTrue(any("$(QEMU)" in l for l in recipe), f"{b.cmd[2]} starts no QEMU")


if __name__ == "__main__":
    unittest.main()
