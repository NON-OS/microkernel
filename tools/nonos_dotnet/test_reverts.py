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
"""The refusals of revert_list.py, each held by a test: the code of each is
undone here (one change at a time), and the test that holds it must then
fail."""

import os
import subprocess
import sys
import unittest

TOOLS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
from nonos_dotnet.revert_list import REVERTS

# Runs TEST with MODULE changed: the new code is run over the module, and
# every module holding a function of the old one by name takes the new.
DRIVER = """
import importlib, sys, unittest
sys.path.insert(0, sys.argv[1])
module, old, new, test = sys.argv[2:6]
m = importlib.import_module(module)
text = open(m.__file__, encoding="utf-8").read()
if text.count(old) != 1:
    sys.exit(3)
before = dict(vars(m))
exec(compile(text.replace(old, new), m.__file__, "exec"), vars(m))
moved = {id(v): vars(m)[k] for k, v in before.items() if vars(m).get(k) is not v}
suite = unittest.defaultTestLoader.loadTestsFromName(test)
for other in list(sys.modules.values()):
    for k, v in list(vars(other).items()) if other else ():
        if id(v) in moved:
            setattr(other, k, moved[id(v)])
with open("/dev/null", "w") as quiet:
    sys.exit(0 if unittest.TextTestRunner(stream=quiet).run(suite).wasSuccessful() else 1)
"""


def run(module, old, new, test):
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE="1")
    # 1 is a failed test alone: an error of the driver ends Python with 1 too,
    # so its own errors are told apart by the text Python prints for them.
    r = subprocess.run([sys.executable, "-c", DRIVER, TOOLS, module, old, new, test],
                       cwd=TOOLS, env=env, capture_output=True, text=True)
    return 2 if "Traceback" in r.stderr else r.returncode


class Reverts(unittest.TestCase):
    def test_each_test_passes_on_the_code_as_it_is(self):
        for module, old, _, test in REVERTS:
            self.assertEqual(run(module, old, old, test), 0, test)

    def test_each_revert_is_caught(self):
        for module, old, new, test in REVERTS:
            self.assertEqual(run(module, old, new, test), 1, f"{module}: {new} was not caught by {test}")


if __name__ == "__main__":
    unittest.main()
