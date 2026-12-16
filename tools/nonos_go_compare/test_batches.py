# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Only serial evidence from the requested Go batches enters the report."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
RUNNER = Path("userland/nonos_go/test-std.sh")
GO_TESTS = RUNNER.parent / "gotests.py"
# The interpreter running the test, by path: a build sandbox has no /usr/bin/env.
NIX = f"#!{sys.executable}\n" + """import os
from pathlib import Path
import re
import sys
if sys.argv[1] == "build":
    print("tests")
    sys.exit(0)
if os.environ["BATCH_VERDICT"] == "failed":
    sys.exit(1)
serial = Path(sys.argv[sys.argv.index("--serial") + 1])

verdict = os.environ["BATCH_VERDICT"]
line = {
    "bad_index": "GOTEST-DONE packages=0 error=bad index",
    "nested_marker": "GOTEST-OUT strings GOTEST-DONE packages=1",
}.get(verdict, "GOTEST-DONE packages=1")
serial.write_text("GOTEST-START strings\\nGOTEST-END strings ok\\n" + line + "\\n")
if not re.search(sys.argv[sys.argv.index("--expect") + 1], line + "\\n"):
    sys.exit(1)
"""


class Batches(unittest.TestCase):
    def setUp(self):
        self.tree = Path(self.enterContext(tempfile.TemporaryDirectory()))
        for parent in (RUNNER.parent, Path("tools"), Path("tests"), Path("bin"), Path("target/go-tests")):
            (self.tree / parent).mkdir(parents=True)
        for path in (RUNNER, GO_TESTS):
            shutil.copyfile(ROOT / path, self.tree / path)
        (self.tree / "tools/nonos-dev-image").write_text("raise SystemExit(0)\n")
        (self.tree / "nonos.toml").write_text("features = []\n")
        (self.tree / "bin/nix").write_text(NIX)
        (self.tree / "bin/nix").chmod(0o700)
        entries = [{"path": p, "name": p, "bin_bytes": 64 * 1024 * 1024, "zip_bytes": 0}
                   for p in ("strconv", "strings")]
        (self.tree / "tests/index.json").write_text(json.dumps(entries))
        (self.tree / "tests/omitted.json").write_text("[]")
        self.output = self.tree / "target/go-tests"

    def run_batch(self, verdict):
        return subprocess.run(
            ["bash", RUNNER, "1"],
            cwd=self.tree, text=True, capture_output=True,
            env=dict(os.environ, PATH=f"{self.tree / 'bin'}:{os.environ['PATH']}",
                     BATCH_VERDICT=verdict, GO_LINUX_JSON=""),
        )

    def packages(self):
        runs = list(self.output.glob("run.*"))
        directory = runs[0] if runs else self.output
        return json.loads((directory / "report.json").read_text())["packages"]

    def test_only_the_selected_batch_enters_the_report(self):
        (self.output / "batch-2.serial").write_text("GOTEST-START strconv\nGOTEST-END strconv ok\n")
        result = self.run_batch("passed")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(list(self.packages()), ["strings"])

    def test_failed_boot_cannot_reuse_the_previous_log(self):
        (self.output / "batch-1.serial").write_text("GOTEST-START strings\nGOTEST-END strings ok\n")
        result = self.run_batch("failed")
        self.assertEqual(result.returncode, 1)
        self.assertEqual(self.packages(), {})
        self.assertIn("did not complete the expected", result.stderr)
        self.assertIn("GOTEST-START strings", (self.output / "batch-1.serial").read_text())

    def test_error_completion_is_not_a_successful_batch(self):
        for verdict in ("bad_index", "nested_marker"):
            with self.subTest(verdict=verdict):
                result = self.run_batch(verdict)
                self.assertEqual(result.returncode, 1)
                self.assertIn("did not complete the expected", result.stderr)
