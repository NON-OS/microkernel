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
"""Twelve refusals of the check, each held by a test: the code of each is
undone here (one change at a time), and the test that holds it must then
fail. The other refusals are held by their tests alone."""

import os
import subprocess
import sys
import unittest

TOOLS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEPS, READS, CHECK = "nonos_dart.test_deps.", "nonos_dart.test_reads.Reads.", "nonos_dart.test_check.Problems."
# (module, old text, new text, the test that must then fail)
REVERTS = (
    ("nonos_dart.deps", "if not sep or len(rev) != 40", "if False and len(rev) != 40",
     DEPS + "Load.test_a_git_entry_not_pinned_to_a_commit_is_refused"),
    ("nonos_dart.deps", 'if not path.startswith(root + "/"):', "if False:",
     DEPS + "Load.test_an_entry_outside_the_root_is_refused"),
    ("nonos_dart.deps", "if compared:", "if True:", DEPS + "Holds.test_an_unknown_name_alone_is_refused"),
    ("nonos_dart.reads", 'if os.path.isfile(os.path.join(tree, p, "BUILD.gn")):', "if True:",
     READS + "test_a_directory_above_an_entry_reaches_it_only_with_a_build_file"),
    ("nonos_dart.reads", "key=len, reverse=True", "key=len", READS + "test_the_deepest_entry_holds_a_path"),
    ("nonos_dart.check", 'bad.append(f"{path}: read by the build ({why}) and not pinned")', "pass",
     CHECK + "test_an_entry_read_and_not_pinned_is_refused"),
    ("nonos_dart.check", 'elif (pin["url"], pin["commit"]) != (e["url"], e["rev"]):', 'elif pin["url"] != e["url"]:',
     CHECK + "test_a_pin_of_another_commit_is_refused"),
    ("nonos_dart.check", "elif path not in replaced:", "elif False:",
     CHECK + "test_a_cipd_entry_read_with_nothing_in_its_place_is_refused"),
    ("nonos_dart.check", 'for path in sorted(set(pinned) - set(read) - {"."}):', "for path in ():",
     CHECK + "test_a_pin_the_build_does_not_read_is_refused"),
    ("nonos_dart.check", ' and deps.holds(e["condition"], env)}', "}",
     CHECK + "test_an_entry_of_another_host_needs_no_pin"),
    ("nonos_dart.check", 'if got != sdk["hash"]:', "if False:", CHECK + "test_the_tree_must_be_the_pinned_one"),
    ("nonos_dart.pins", 'if paths.count(".") != 1:', "if False:",
     "nonos_dart.test_check.Form.test_each_part_is_held"),
)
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
