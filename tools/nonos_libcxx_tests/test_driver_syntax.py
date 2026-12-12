# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The native C and C++ drivers pass syntax-only jobs to the compiler."""

import os
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


class DriverSyntax(unittest.TestCase):
    def setUp(self):
        self.work = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.sysroot = self.work / "sysroot"
        self.sysroot.mkdir()
        compiler = self.work / "clang"
        compiler.write_text("""#!/bin/sh
if [ "$1" = "-print-resource-dir" ]; then
    printf '/compiler/resource\n'
    exit 0
fi
printf '%s\n' "$@"
""")
        compiler.chmod(0o755)
        (self.work / "clang++").symlink_to(compiler)
        self.environment = dict(os.environ, PATH=f"{self.work}{os.pathsep}{os.environ['PATH']}")

    def render(self, template):
        driver = self.work / "driver"
        text = (ROOT / template).read_text()
        driver.write_text(text.replace("@SYSROOT@", str(self.sysroot))
                          .replace("@TRIPLE@", "x86_64-unknown-linux-musl").replace("@MARCH@", ""))
        return driver

    def check_syntax(self, template, *arguments):
        run = subprocess.run(
            ["bash", self.render(template), "-fsyntax-only", *arguments],
            env=self.environment, check=True, capture_output=True, text=True,
        )
        compiler_arguments = run.stdout.splitlines()
        self.assertIn("-fsyntax-only", compiler_arguments)
        self.assertIn(f"--sysroot={self.sysroot}", compiler_arguments)
        self.assertNotIn("-static-pie", compiler_arguments)
        self.assertFalse(any(arg.endswith((".a", ".o")) for arg in compiler_arguments))

    def test_c_syntax_does_not_require_linker_inputs(self):
        self.check_syntax("userland/nonos_musl/nonos-cc.in", "program.c")

    def test_cpp_syntax_does_not_require_the_experimental_archive(self):
        self.check_syntax("userland/nonos_libcxx/nonos-c++.in", "-fexperimental-library", "program.cpp")

    def test_a_language_the_caller_names_stops_before_the_c_library(self):
        run = subprocess.run(
            ["bash", self.render("userland/nonos_musl/nonos-cc.in"), "-x", "c", "conftest.c", "-o", "conftest"],
            env=self.environment, check=True, capture_output=True, text=True,
        )
        args = run.stdout.splitlines()
        libc = args.index(f"{self.sysroot}/lib/libc.a")
        self.assertEqual(args[libc - 2:libc], ["-x", "none"])
        self.assertLess(args.index("conftest.c"), libc - 2)

