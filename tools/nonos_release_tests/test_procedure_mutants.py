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

"""Each rule of the SC-3, SC-4 and REL-3 steps (procedure_mutants.json),
broken in a copy of the procedure, must fail the suite the mutant names; the
unmutated copy must pass each suite, and a mutant that no longer applies
exactly once fails too, so none rots into testing nothing."""

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
MUTANTS = json.loads((HERE / "procedure_mutants.json").read_text())
PROCEDURE = ROOT / "nonos-ci" / "release_procedure"
COPY = tuple(f"nonos-ci/release_procedure/{p.name}" for p in sorted(PROCEDURE.glob("*.py"))) + (
    "nonos-ci/release_verify.py",
    "tools/nonos_sbom/__init__.py", "tools/nonos_sbom/image.py", "tools/nonos_sbom/test_image.py",
    "tools/nonos_release_tests/__init__.py", "tools/nonos_release_tests/test_procedure_sbom.py",
    "tools/nonos_release_tests/test_procedure_rebuilt.py", "tools/nonos_release_tests/test_procedure_changelog.py",
    "tools/nonos_release_tests/test_procedure_sums.py",
    "CHANGELOG-0.9.3.md", "CHANGELOG-0.9.4.md")


SUITES = sorted({m["suite"] for m in MUTANTS})


def suite(tree: Path, name: str) -> int:
    try:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", name],
                              cwd=tree / "tools", stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                              check=False, timeout=300).returncode
    except subprocess.TimeoutExpired:
        return 1


class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_its_suite_kills_it(self):
        with tempfile.TemporaryDirectory() as d:
            tree = Path(d)
            for rel in COPY:
                (tree / rel).parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(ROOT / rel, tree / rel)
            # The changelogs link into docs/, read and never mutated.
            (tree / "docs").symlink_to(ROOT / "docs", target_is_directory=True)
            for name in SUITES:
                self.assertEqual(suite(tree, name), 0, f"the unmutated copy fails {name}")
            stale, survivors = [], []
            for m in MUTANTS:
                path = tree / m["file"]
                text = path.read_text()
                if text.count(m["old"]) != 1:
                    stale.append(m["name"])
                    continue
                path.write_text(text.replace(m["old"], m["new"]))
                survivors += [m["name"]] if suite(tree, m["suite"]) == 0 else []
                path.write_text(text)
            self.assertEqual((stale, survivors), ([], []), "(no longer apply once, survive)")


if __name__ == "__main__":
    unittest.main()
