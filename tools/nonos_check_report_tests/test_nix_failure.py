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


"""A flake check that did not evaluate once ended `make check` with a Python
traceback and nothing else: the tool ran nix with its output captured and
threw the text away when nix failed. nonos-check-report now ends such a run
with what nix said, and a non-zero status."""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
TOOL = os.path.join(os.path.dirname(HERE), "nonos-check-report")
CAUSE = "error: nonos.toml: this check does not evaluate"
# A stand-in nix: the system and the names answer, the derivation paths fail.
FAKE = """#!/bin/sh
case "$*" in
  *currentSystem*) printf x86_64-linux ;;
  *attrNames*) printf '["config"]' ;;
  *) echo "{cause}" >&2; exit {status} ;;
esac
"""


def run(status):
    with tempfile.TemporaryDirectory() as tmp:
        fake = Path(tmp) / "bin" / "nix"
        fake.parent.mkdir()
        fake.write_text(FAKE.format(cause=CAUSE, status=status))
        fake.chmod(0o755)
        env = dict(os.environ, PATH=f"{fake.parent}{os.pathsep}{os.environ['PATH']}")
        return subprocess.run([sys.executable, TOOL, "--receipts", str(Path(tmp) / "receipts")],
                              cwd=tmp, env=env, capture_output=True, text=True)


class NixFailure(unittest.TestCase):
    def test_a_failed_evaluation_says_what_nix_said(self):
        r = run(1)
        self.assertNotEqual(r.returncode, 0)
        self.assertIn(CAUSE, r.stderr)
        self.assertIn("nix eval failed, status 1", r.stderr)
        self.assertNotIn("Traceback", r.stderr)

    def test_the_names_are_printed_before_the_failure(self):
        r = run(1)
        self.assertIn("NONOS checks for x86_64-linux: 1 to build", r.stdout)

    def test_the_status_of_nix_is_named(self):
        self.assertIn("nix eval failed, status 7", run(7).stderr)


if __name__ == "__main__":
    unittest.main()
