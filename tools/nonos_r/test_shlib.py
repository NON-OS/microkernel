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
"""static-pkgs.sh shlib: the nonos-shlib it writes runs where only its own
tools are on PATH and there is no /usr/bin/env to find bash, as in the nix
sandbox, and makes an archive of the objects it is given."""

import os
import stat
import subprocess
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
# reverts.sh points this at a changed copy.
STATIC_PKGS = os.environ.get("NONOS_R_STATIC_PKGS", os.path.join(ROOT, "userland/nonos_r/static-pkgs.sh"))


class Shlib(unittest.TestCase):
    def test_nonos_shlib_runs_with_no_bash_on_path(self):
        with tempfile.TemporaryDirectory() as tmp:
            subprocess.run(["bash", STATIC_PKGS, "shlib", tmp], check=True)
            shlib = os.path.join(tmp, "nonos-shlib")
            with open(shlib, encoding="utf-8") as f:
                interpreter = f.readline()[2:].strip()
            self.assertTrue(os.path.isabs(interpreter) and os.access(interpreter, os.X_OK), interpreter)
            tools = os.path.join(tmp, "tools")
            os.mkdir(tools)
            for name, body in (("rm", ":"), ("llvm-ar", f'echo "$@" > {tmp}/ar-args')):
                with open(os.path.join(tools, name), "w", encoding="utf-8") as f:
                    f.write(f"#!{interpreter}\n{body}\n")
                os.chmod(os.path.join(tools, name), stat.S_IRWXU)
            subprocess.run([shlib, "-shared", "-o", "libRblas.so", "blas.o", "blas2.o"],
                           check=True, cwd=tmp, env={"PATH": tools})
            with open(os.path.join(tmp, "ar-args"), encoding="utf-8") as f:
                self.assertEqual(f.read().split(), ["rcD", "libRblas.so", "blas.o", "blas2.o"])


if __name__ == "__main__":
    unittest.main()
