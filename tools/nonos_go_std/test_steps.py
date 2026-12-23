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
import unittest
from pathlib import Path

from nonos_go_std import steps

GO_STD_STEPS = (Path(__file__).resolve().parent.parent.parent / "userland/nonos_go/test/go-std.steps").read_text()


class Steps(unittest.TestCase):
    def test_the_setup_of_go_std_steps_comes_first_once(self):
        out = steps.steps(GO_STD_STEPS, [2, 3]).splitlines()
        head = steps.setup(GO_STD_STEPS)
        self.assertEqual(out[:len(head)], head)
        self.assertEqual(out.count("shot:console"), 1)

    def test_the_first_batch_is_the_kernel_tool_and_each_further_one_installed(self):
        out = steps.steps(GO_STD_STEPS, [2, 3, 5]).splitlines()
        self.assertEqual(out.count("type:go-std resume"), 5)
        self.assertEqual(out.count("type:install go-std-3 resume"), 5)
        self.assertEqual(out.count("type:install go-std-5 resume"), 5)
        self.assertNotIn("type:install go-std-2 resume", out)

    def test_each_batch_waits_for_its_own_summary_before_the_next_starts(self):
        out = steps.steps(GO_STD_STEPS, [2, 3]).splitlines()
        self.assertLess(out.index("until:(batch 2):900"), out.index("type:install go-std-3 resume"))
        self.assertEqual(out[-1], "until:(batch 3):900")

    def test_each_round_stops_the_program_before_it_starts_one(self):
        out = steps.steps(GO_STD_STEPS, [2, 3]).splitlines()
        first = out.index("type:install go-std-3 resume")
        self.assertIn("key:ctrl+c", out[first - 3:first])

    def test_steps_without_a_console_shot_are_refused(self):
        with self.assertRaisesRegex(ValueError, "no shot:console line"):
            steps.steps("key:ret\n", [1])


if __name__ == "__main__":
    unittest.main()
