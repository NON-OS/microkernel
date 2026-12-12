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
"""The objects of perl-test are held to -Werror; interp.c, which includes
perl.h, waives only -Wc++-keyword, which the C++ compatibility warnings of
the Perl cflags raise on the wchar_t of the generated proto.h."""

import os
import re
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))


def recipe(target):
    with open(os.path.join(ROOT, "userland", "nonos_perl", "suite", "perl-test.mk")) as f:
        text = f.read()
    rule = re.search(r"(?m)^\$\(PERL_TEST_DIR\)/" + re.escape(target) + r":.*\n((?:\t.*\n?)+)", text)
    return rule.group(1)


class SuiteFlags(unittest.TestCase):
    def test_interp_waives_only_cxx_keyword(self):
        words = recipe("interp$(OBJ_EXT)").split()
        self.assertIn("-Werror", words)
        waived = [w for w in words if w.startswith("-Wno-error") or w.startswith("-Wno-")]
        self.assertEqual(waived, ["-Wno-error=c++-keyword"])
        self.assertLess(words.index("-Werror"), words.index("-Wno-error=c++-keyword"))

    def test_runner_waives_nothing(self):
        words = recipe("runner$(OBJ_EXT)").split()
        self.assertIn("-Werror", words)
        self.assertEqual([w for w in words if w.startswith("-Wno-")], [])


if __name__ == "__main__":
    unittest.main()
