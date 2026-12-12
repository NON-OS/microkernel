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
"""GIVEN is exactly what the shims of the runner export, so select.py
leaves out a case that calls anything else of ct, ct_event or
test_server."""

import os
import re
import unittest

from nonos_erlang.given import GIVEN, SHIMS

SUITE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "userland",
                     "nonos_erlang", "suite")


def exports(module):
    with open(os.path.join(SUITE, module + ".erl"), encoding="utf-8") as f:
        text = f.read()
    found = set()
    for block in re.findall(r"^-export\(\[(.*?)\]\)\.", text, re.M | re.S):
        for fa in re.findall(r"([a-z][A-Za-z0-9_]*)\s*/\s*(\d+)", block):
            found.add(f"{module}:{fa[0]}/{fa[1]}")
    return found


class Given(unittest.TestCase):
    def test_given_is_what_the_shims_export(self):
        exported = set()
        for m in SHIMS:
            exported |= exports(m)
        self.assertEqual(exported, set(GIVEN))

    def test_every_given_function_is_of_a_shim(self):
        for g in GIVEN:
            self.assertIn(g.split(":", 1)[0], SHIMS)


if __name__ == "__main__":
    unittest.main()
