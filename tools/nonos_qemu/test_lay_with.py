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
"""--with: a file laid on a new data disk beside those of a tier, as tide-fit
fitted model, passed to the plan of the tier planner and never to its fetch."""

import os
import sys
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))

from nonos_qemu import disk  # noqa: E402


class LayWith(unittest.TestCase):
    def test_the_file_goes_to_the_plan_beside_the_tier(self):
        calls = []
        with mock.patch.object(disk.subprocess, "call", lambda c: calls.append(c) or 0), \
                mock.patch.object(disk.os, "makedirs"):
            disk.lay_models("/d.img", ["coder-v2-lite"], ["fit"])
        fetch, plan = calls
        self.assertNotIn("--with", fetch)
        at = plan.index("--with")
        self.assertEqual(plan[at + 1], os.path.abspath("fit"))
        self.assertIn("--fresh", plan)
        self.assertEqual(plan[plan.index("plan") + 1], "coder-v2-lite")

    def test_without_one_the_plan_is_the_tiers(self):
        calls = []
        with mock.patch.object(disk.subprocess, "call", lambda c: calls.append(c) or 0), \
                mock.patch.object(disk.os, "makedirs"):
            disk.lay_models("/d.img", ["qwen3-8b"])
        self.assertTrue(all("--with" not in c for c in calls))


if __name__ == "__main__":
    unittest.main()
