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
"""The report over planted profiles: the module of a path at each depth,
and what left no code, which is a file no profile has a live line in, and
a function with a body none of its lines ran in any profile. A line live
in one profile keeps a file and a function off the list for all of them."""

import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace

from . import report

A = "fn used() {\n    work();\n}\nfn unused() {\n    rest();\n}\n"


class Report(unittest.TestCase):
    def test_module_of(self):
        self.assertEqual(report.module_of("lib.rs"), "(root)")
        self.assertEqual(report.module_of("log/api.rs"), "log")
        self.assertEqual(report.module_of("arch/x86_64/cpu/tsc.rs"), "arch/x86_64")

    def test_without_code_joins_profiles(self):
        with tempfile.TemporaryDirectory() as d:
            src = Path(d) / "src"
            (src / "m").mkdir(parents=True)
            a, b, c = src / "m" / "a.rs", src / "m" / "b.rs", src / "m" / "c.rs"
            a.write_text(A)
            b.write_text(A)
            c.write_text(A)
            one = SimpleNamespace(src=str(src), files=[a, b], live={str(a): {2}})
            two = SimpleNamespace(src=str(src), files=[a, c], live={str(c): {5}})
            files, funcs = report.without_code([one, two])
        self.assertEqual(files, ["m/b.rs"])
        self.assertEqual(funcs, [("m/a.rs", 4, 6, "unused"), ("m/c.rs", 1, 3, "used")])


if __name__ == "__main__":
    unittest.main()
