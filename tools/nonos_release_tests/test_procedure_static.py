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
"""S3 holds a release to every static check of the flake, as CI holds a
commit: the names come from tools/nix/checks.nix, so a check added there
joins S3, and one failing check fails the step."""

import os
import sys
import tempfile
import unittest
from types import SimpleNamespace
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "nonos-ci"))

from release_procedure import checks_tree  # noqa: E402
from release_procedure.shell import Ctx  # noqa: E402
from release_procedure.step import FAILED, PASSED  # noqa: E402

NIX = """  staticChecks = {
    static-hygiene = static "hygiene" (scripts [
    static-release-trust =
      let
        slugs = [ ];
      in static "release-trust" ''
    static-tree = static "tree" ''
  };
  driftChecks = {
    drift-inputs = drift "inputs" ''
"""


NIX_FAIL = """static-tree> [ok] tools/nonos_llvm: its suite passes
static-tree> ::error::tools/nonos_rustc: its suite fails
static-evidence> -      "proof_crates": 266
static-evidence> +      "proof_crates": 267
error: Cannot build '/nix/store/x-static-tree.drv'.
       Reason: builder failed with exit code 1.
"""


class StaticChecks(unittest.TestCase):
    def test_a_new_entry_a_ratchet_refuses_is_the_cause(self):
        out = ("static-hygiene> stubs: 349 sites, 0 closed since the baseline, 0 new\n"
               "static-hygiene> stubs: new admission of unsupported work at a/error.rs:28\n"
               "error: Cannot build '/nix/store/x-static-hygiene.drv'.\n")
        self.assertEqual(checks_tree.causes(out), ["static-hygiene> stubs: new admission of unsupported work at a/error.rs:28"])

    def test_a_failure_reports_the_cause_not_the_nix_tail(self):
        self.assertEqual(checks_tree.causes(NIX_FAIL), [
            "static-tree> ::error::tools/nonos_rustc: its suite fails",
            'static-evidence> -      "proof_crates": 266',
            'static-evidence> +      "proof_crates": 267'])

    def test_every_static_check_of_the_flake_is_named(self):
        self.assertEqual(checks_tree.static_names(NIX), ["static-hygiene", "static-release-trust", "static-tree"])

    def verdict(self, failing):
        with tempfile.TemporaryDirectory() as root:
            os.makedirs(os.path.join(root, "tools", "nix"))
            with open(os.path.join(root, checks_tree.CHECKS), "w") as f:
                f.write(NIX)
            built = []

            def run(ctx, name, argv, **_):
                built.append(argv[-1].rsplit(".", 1)[1])
                return (1, "failed\n") if argv[-1].endswith(failing) else (0, "")
            with mock.patch.object(checks_tree, "run", run):
                result = checks_tree.static(Ctx(root, root, SimpleNamespace()))
        return result.verdict, built

    def test_one_failing_check_fails_the_step_and_every_check_is_built(self):
        every = ["static-hygiene", "static-release-trust", "static-tree"]
        self.assertEqual(self.verdict("static-hygiene"), (FAILED, every))
        self.assertEqual(self.verdict("none"), (PASSED, every))


if __name__ == "__main__":
    unittest.main()
