# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The runner applies ONLY to test names before it invokes a compiler."""

import os
from pathlib import Path
import subprocess
import tempfile
import unittest

from nonos_libcxx_tests import select

ROOT = Path(__file__).resolve().parents[2]
RUNNER = ROOT / "userland/nonos_libcxx/test/build-libcxx-test.sh"


class BuildFilter(unittest.TestCase):
    def setUp(self):
        tree = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.source = tree / "libcxx"
        tests = self.source / "test/std/containers"
        tests.mkdir(parents=True)
        for name in ("vector", "map"):
            (tests / f"{name}.pass.cpp").write_text("int main(int, char**) {}\n")
            (tests / f"{name}_files.pass.cpp").write_text("// FILE_DEPENDENCIES: input.txt\n")
        self.output = tree / "output"

    def run_filter(self, pattern):
        return subprocess.run(
            ["bash", RUNNER, self.source, self.output],
            env=dict(os.environ, ONLY=pattern, TEST_CXX="false", TEST_CC="false", JOBS="1",
                     TEST_MODULES=str(self.output / "module-sources")),
            capture_output=True, text=True,
        )

    def names(self, manifest):
        return [line.split("\t", 1)[0] for line in (self.output / manifest).read_text().splitlines()]

    def test_only_selects_a_name_and_limits_the_skip_report(self):
        run = self.run_filter("^std/containers/vector(_files)?$")
        # No toolchain is needed to exercise the selection before compilation.
        self.assertNotEqual(run.returncode, 0)
        self.assertEqual(self.names("tests.txt"), ["std/containers/vector"])
        self.assertEqual(self.names("skips.txt"), ["std/containers/vector_files"])
        self.assertEqual((self.output / "build-failures.txt").read_text(),
                         "std/containers/vector build-failed\n")

    def test_a_long_manifest_row_reaches_the_compiler(self):
        component = "case_" + "x" * 50
        name = f"std/containers/{component}/{component}/{component}/long_case"
        source = self.source / "test" / f"{name}.pass.cpp"
        source.parent.mkdir(parents=True)
        source.write_text("int main(int, char**) {}\n")
        run = self.run_filter(f"^{name}$")
        manifest = self.output / "tests.txt"
        self.assertTrue(manifest.exists(), run.stderr)
        self.assertGreater(manifest.stat().st_size, 256)
        self.assertEqual((self.output / "build-failures.txt").read_text(),
                         f"{name} build-failed\n")

    def test_only_does_not_match_an_internal_test_identifier(self):
        entries, _ = select.choose(self.source)
        internal = next(ident for name, ident, *_ in entries if name == "std/containers/vector")
        run = self.run_filter(f"^{internal}$")
        self.assertNotEqual(run.returncode, 0)
        self.assertIn("ONLY matched no runnable test names", run.stderr)
        self.assertEqual((self.output / "build-failures.txt").read_text(), "")

    def test_selected_module_case_requires_sources_before_compilation(self):
        source = self.source / "test/std/containers/vector.pass.cpp"
        source.write_text("// MODULE_DEPENDENCIES: std\nimport std;\n")
        run = self.run_filter("^std/containers/vector$")
        self.assertNotEqual(run.returncode, 0)
        self.assertIn("missing module source", run.stderr)
        self.assertEqual((self.output / "build-failures.txt").read_text(), "")

    def test_an_invalid_filter_refuses_before_compilation(self):
        run = self.run_filter("[")
        self.assertNotEqual(run.returncode, 0)
        self.assertNotEqual(run.stderr, "")
        self.assertEqual((self.output / "build-failures.txt").read_text(), "")
