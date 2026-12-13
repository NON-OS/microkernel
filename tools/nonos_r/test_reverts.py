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
"""Each check of the tools of R held by taking its code back out: the code
of a module is changed in a fresh interpreter (the old text must be found
once), and the test that holds it must then fail. The checks that need the
built R (the port of how R starts a program, the name match of dynload.c,
the .Rout.save compare, the cleanup hook of end.c and the 16 MiB bound) are
held the same way by userland/nonos_r/test/reverts.sh."""

import os
import subprocess
import sys
import unittest

TOOLS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SOURCE, SELECT, STARTS = "nonos_r.test_source.Source.", "nonos_r.test_select.Select.", "nonos_r.test_starts.Starts."
# (module, old text, new text, the test that must then fail)
REVERTS = (
    ("nonos_r.source", "return str(fetch(cache, a.file, a.url, a.sha256))", "return os.path.join(cache, a.file)",
     SOURCE + "test_another_sha256_is_never_taken"),
    ("nonos_r.source", "if first != top or not (dest == base or dest.startswith(base + os.sep)):", "if False:",
     SOURCE + "test_a_member_outside_the_top_directory_is_refused"),
    ("nonos_r.source", "if m.issym() and m.name in pins.PASSED_LINKS:", "if m.issym():",
     SOURCE + "test_a_link_is_refused_unless_passed_and_never_made"),
    ("nonos_r.select", 'raise SystemExit(f"nonos_r: line {n} is not a run or skip line: {line}")', "continue",
     SELECT + "test_an_unknown_line_is_refused"),
    ("nonos_r.select", "if not present(tree, f):", "if False:", SELECT + "test_a_run_line_with_no_file_is_refused"),
    ("nonos_r.starts", 'out = [f"{pid} {json.dumps(a)}" for pid, a in execs[1:] if a not in allowed]', "out = []",
     STARTS + "test_another_program_is_refused"),
    ("nonos_r.starts", 'out += [f"{pid} ran no program (a fork)" for pid in made if pid not in ran]', "pass",
     STARTS + "test_a_process_that_runs_no_program_is_refused"),
    ("nonos_seal.store", "(JAVA_TEST_FEATURE, JAVA_TEST_GROUP),\n                           (R_TEST_FEATURE, R_TEST_GROUP)):",
     "(JAVA_TEST_FEATURE, JAVA_TEST_GROUP)):",
     "nonos_dev_image_tests.test_store_r_test.RTestPackInStore.test_a_release_with_the_feature_is_refused"),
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
