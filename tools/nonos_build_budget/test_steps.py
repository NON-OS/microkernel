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
"""The [STEP] lines of a build: each step, as the next starts or the build
ends, prints its wall time and how far the disk grew in it; the seal marks
each of its six phases and nonos-dev-image each of its steps, so a build
shows where its disk goes."""

import os
import re
import unittest

from nonos_build_budget.line import Steps

TOOLS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


class Lines(unittest.TestCase):
    def steps(self):
        self.now, self.disk, self.lines = 0.0, 10e9, []
        return Steps(clock=lambda: self.now, used=lambda: self.disk,
                     out=lambda line, flush: self.lines.append(line))

    def test_each_step_ends_with_its_time_and_disk(self):
        s = self.steps()
        s("seal 1/6 inputs")
        self.now, self.disk = 12.5, 13.25e9
        s("seal 2/6 capsules")
        self.now, self.disk = 20.0, 12.0e9
        s.close()
        self.assertEqual(self.lines, ["[STEP] seal 1/6 inputs wall=12.5s disk=+3.25GB",
                                      "[STEP] seal 2/6 capsules wall=7.5s disk=-1.25GB"])

    def test_close_prints_once_and_nothing_before_a_step(self):
        s = self.steps()
        s.close()
        s("a")
        s.close()
        s.close()
        self.assertEqual(len(self.lines), 1)


class Marked(unittest.TestCase):
    def read(self, *parts):
        with open(os.path.join(TOOLS, *parts), encoding="utf-8") as f:
            return f.read()

    def test_the_seal_marks_its_six_phases_and_closes(self):
        text = self.read("nonos_seal", "__main__.py")
        self.assertEqual(re.findall(r'phase\("\[(\d)/6\]', text), list("123456"))
        self.assertNotRegex(text, r'say\("\[\d/6\]')
        self.assertRegex(text, r"try:\n        return seal\(steps\)\n    finally:\n        steps.close\(\)")
        self.assertLess(text.index("steps.close()\n    say(f\"\\nsealed"), len(text))

    def test_the_dev_image_marks_the_seal_as_a_step(self):
        text = self.read("nonos-dev-image")
        self.assertRegex(text, r"try:\n        return build\(steps\)\n    finally:\n        steps.close\(\)")
        self.assertLess(text.index('steps("dev-image seal")'), text.index("kernel_fit.sealed("))


if __name__ == "__main__":
    unittest.main()
