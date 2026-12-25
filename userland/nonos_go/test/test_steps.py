#!/usr/bin/env python3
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

"""What the steps of a booted go-test row type at the console, held to the
rule of the runner (patch 0024, cmd/go/internal/nonosrun): a subcommand
that reads a module is told to read it only, with a -mod the runner admits.
A run typed without it is refused with EINVAL and ends with exit code 22,
before the go tool builds anything.

  python3 -m unittest discover -s userland/nonos_go/test -p 'test_*.py'
"""

import re
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
PATCH = HERE.parent / "patches" / "0024-syscall-cmd-go-tool-and-named-starts-and-the-go-test-runner.patch"


def runner_list(name):
    """A list the runner declares in nonosrun.go, as the patch adds it."""
    text = PATCH.read_text()
    found = re.search(r"^\+\s*" + name + r"\s*=\s*\[\]string\{([^}]*)\}", text, re.M)
    if not found:
        raise AssertionError(f"patch 0024 declares no {name}")
    return re.findall(r'"([^"]+)"', found.group(1))


def typed_runs():
    """Each go-test run a steps file of this folder types: (file, args)."""
    for steps in sorted(HERE.glob("*.steps")):
        for line in steps.read_text().splitlines():
            if line.startswith("type:go-test "):
                yield steps.name, line[len("type:go-test "):].split()


def mod_of(args):
    """The value of the last -mod in args, as the go flag parser reads it."""
    mod = None
    for i, tok in enumerate(args):
        name, _, value = tok.lstrip("-").partition("=")
        if tok.startswith("-") and name == "mod":
            mod = value if value else (args[i + 1] if i + 1 < len(args) else "")
    return mod


class TypedRuns(unittest.TestCase):
    def test_the_runner_rule_is_read_from_the_patch(self):
        self.assertEqual(runner_list("NeedsMod"), ["build", "list"])
        self.assertEqual(runner_list("Mods"), ["readonly", "vendor"])

    def test_go_test_types_a_build(self):
        runs = [args for name, args in typed_runs() if name == "go-test.steps"]
        self.assertEqual(len(runs), 1, "go-test.steps types one run")
        self.assertEqual(runs[0][0], "build")

    def test_every_run_that_reads_a_module_reads_it_only(self):
        needs, mods = runner_list("NeedsMod"), runner_list("Mods")
        for name, args in typed_runs():
            with self.subTest(steps=name, args=args):
                if args and args[0] in needs:
                    self.assertIn(mod_of(args[1:]), mods, "the runner refuses it with EINVAL")

    def test_the_row_waits_for_lines_not_for_long_fixed_times(self):
        lines = (HERE / "go-test.steps").read_text().splitlines()
        waits = [int(l.split(":")[1]) for l in lines if l.startswith("wait:")]
        self.assertLessEqual(max(waits), 60, "a fixed wait past a minute is a then: line")
        run = lines.index("type:go-test build -mod=readonly")
        after = [l for l in lines[run + 1 :] if l and not l.startswith("#")]
        self.assertEqual(after[:2], ["key:ret", "then:hello: ok:1800"], "the last line ends it")

    def test_a_flag_is_read_as_the_go_tool_reads_it(self):
        self.assertEqual(mod_of(["-mod=readonly"]), "readonly")
        self.assertEqual(mod_of(["--mod", "vendor"]), "vendor")
        self.assertEqual(mod_of(["-mod=mod", "-mod=readonly"]), "readonly")
        self.assertIsNone(mod_of(["-v", "."]))


if __name__ == "__main__":
    unittest.main()
