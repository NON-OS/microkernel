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
"""Each rule of the test262 lane, broken one at a time (mutants.json), must
fail its suites: the reader of a log (a Result line inside an error line, an
error per line, strict mode apart, the losses, an unfinished run), the
embedder of the suite of QuickJS-ng, the steps, the tree digest, and the
main of the runner (qjs_suite.c). Each mutant is applied to a copy of the
files; the unmutated copy must pass, and a mutant that no longer applies
exactly once fails too, so none rots into testing nothing. The main of the
runner is built by clang, so without it nothing is weighed."""

import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
COPY = ("tools/nonos_test262", "tools/nonos_libc_compare", "userland/nonos_js/test262",
        "userland/nonos_musl/test/libc-test.steps")
SUITES = ("nonos_test262.test_test262", "nonos_test262.test_embed", "nonos_test262.test_qjs_suite")
MUTANTS = json.loads((HERE / "mutants.json").read_text())


def suites(tree: Path) -> int:
    """The exit status of the suites in `tree`; a hang fails."""
    try:
        return subprocess.run([sys.executable, "-B", "-m", "unittest", *SUITES], cwd=tree / "tools",
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                              check=False, timeout=120).returncode
    except subprocess.TimeoutExpired:
        return 1


@unittest.skipUnless(shutil.which("clang"), "needs clang")
class Mutants(unittest.TestCase):
    def test_each_mutant_applies_once_and_a_suite_kills_it(self):
        with tempfile.TemporaryDirectory() as d:
            tree = Path(d)
            for rel in COPY:
                (tree / rel).parent.mkdir(parents=True, exist_ok=True)
                copy = shutil.copytree if (ROOT / rel).is_dir() else shutil.copyfile
                copy(ROOT / rel, tree / rel, **({"ignore": shutil.ignore_patterns("__pycache__")}
                                                if (ROOT / rel).is_dir() else {}))
            self.assertEqual(suites(tree), 0, "the unmutated copy fails")
            stale, survivors = [], []
            for m in MUTANTS:
                path = tree / m["file"]
                text = path.read_text()
                if text.count(m["old"]) != 1:
                    stale.append(m["name"])
                    continue
                path.write_text(text.replace(m["old"], m["new"]))
                survivors += [m["name"]] if suites(tree) == 0 else []
                path.write_text(text)
            self.assertEqual((stale, survivors), ([], []), "(no longer apply once, survive)")


if __name__ == "__main__":
    unittest.main()
