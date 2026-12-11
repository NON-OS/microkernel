# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The C++ runner accepts compiler executables at paths with spaces."""

import os
import subprocess
import tempfile
import unittest
from pathlib import Path

RUNNER = Path(__file__).resolve().parents[2] / "userland/nonos_libcxx/test/build-libcxx-test.sh"


class CompilerPaths(unittest.TestCase):
    def tool(self, name, body):
        path = self.tools / name
        path.write_text("#!/bin/sh\nset -eu\n" + body)
        path.chmod(0o755)
        return str(path)

    def test_module_case_compiles_and_links_with_spaced_compiler_paths(self):
        tree = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.tools = tree / "compiler tools"
        self.tools.mkdir()
        source = tree / "library source"
        case = source / "test/std/modules/sample.pass.cpp"
        case.parent.mkdir(parents=True)
        case.write_text("// MODULE_DEPENDENCIES: std.compat\nint main() {}\n")
        modules = tree / "compiler modules"
        modules.mkdir()
        for module in ("std", "std.compat"):
            (modules / f"{module}.cppm").touch()
        out = tree / "output files"
        trace = tree / "compiler calls"
        compiler = """printf '%s\n' "$0" >> "$TRACE"
while [ "$#" -gt 1 ]; do
    if [ "$1" = "-o" ]; then
        : > "$2"
        exit 0
    fi
    shift
done
exit 2
"""
        cc = self.tool("nonos c", compiler)
        cxx = self.tool("nonos cxx", compiler)
        environment = dict(
            os.environ, ONLY="^std/modules/sample$", JOBS="1", TRACE=str(trace),
            TEST_CC=cc, TEST_CXX=cxx, TEST_MODULES=str(modules),
            NM=self.tool("symbols", "printf '0 T main\n0 T _Znwm\n'\n"),
            READELF=self.tool("sections", "exit 0\n"),
            OBJCOPY=self.tool("copy object", "for argument do previous=${last:-}; last=$argument; done\n"
                              'cp "$previous" "$last"\n'),
        )

        result = subprocess.run(
            ["bash", RUNNER, source, out], env=environment, capture_output=True, text=True,
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((out / "built.txt").read_text().split("\t", 1)[0], "std/modules/sample")
        self.assertTrue((out / "libcxx-test").is_file())
        self.assertEqual(trace.read_text().splitlines(), [cxx, cxx, cxx, cc, cc, cc, cxx])
