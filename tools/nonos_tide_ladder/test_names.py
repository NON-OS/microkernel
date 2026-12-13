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

"""Every global name a module of the ladder reads is bound when it loads.

A name used and never imported fails only when its line runs: the summary
of a whole ladder of boots, as `prov` did at the end of the 8g run.
"""

import builtins
import importlib
import os
import symtable
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))


def unbound(name):
    """The global names module `name` of this package reads but does not bind."""
    module = importlib.import_module(f"{__package__}.{name}")
    with open(module.__file__, encoding="utf-8") as f:
        table = symtable.symtable(f.read(), module.__file__, "exec")
    bound = set(vars(module)) | set(dir(builtins))
    out, tables = set(), [table]
    while tables:
        t = tables.pop()
        tables.extend(t.get_children())
        for s in t.get_symbols():
            if s.is_referenced() and (s.is_global() or t is table) and s.get_name() not in bound:
                out.add(s.get_name())
    return sorted(out)


class Names(unittest.TestCase):
    def test_every_module_binds_the_names_it_reads(self):
        names = sorted(f[:-3] for f in os.listdir(HERE) if f.endswith(".py"))
        for name in names:
            with self.subTest(module=name):
                self.assertEqual(unbound(name), [])


if __name__ == "__main__":
    unittest.main()
