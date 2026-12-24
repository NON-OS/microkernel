# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The python tree of tools/nonos_toolchain_trees: the standard library laid
as files from the zip of the build, each bytecode file under __pycache__
with the tag of the build so the file loader takes it, and the test suite,
its runner and the wheels of the packages drive left out."""

import os
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

from nonos_toolchain_trees import __main__ as cli, python, rules  # noqa: E402

MODULES = ("os", "encodings/__init__", "json/decoder")


def built(top, members=None):
    """An OUT of userland/nonos_cpython/build.sh with a library of `members`."""
    lib = Path(top, "lib")
    for rel in ("bin/cpython", "lib/python3.14/os.py", "lib/python3.14/build-details.json",
                "lib/python3.14/lib-dynload/README", "lib/python314-tests.zip",
                "lib/nonos_regrtest.py", "lib/nonos-regrtest.pth", "pip.conf",
                "lib/python3.14/wheels/pip-25.0-py3-none-any.whl",
                "lib/python3.14/site-packages/pip.pth"):
        Path(top, rel).parent.mkdir(parents=True, exist_ok=True)
        Path(top, rel).write_bytes(rel.encode())
    Path(top, "bin/cpython").chmod(0o755)
    names = members or [m + ext for m in MODULES for ext in (".py", ".pyc")]
    with zipfile.ZipFile(lib / "python314.zip", "w") as z:
        for name in names:
            z.writestr(name, name)
    return top


class Python(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.out = os.path.join(self.dir.name, "python")

    def test_the_library_is_laid_as_files_with_bytecode_in_pycache(self):
        python.lay(built(os.path.join(self.dir.name, "src")), self.out)
        lib = "lib/python3.14"
        want = {"bin/cpython", f"{lib}/build-details.json", f"{lib}/lib-dynload/README",
                f"{lib}/os.py", f"{lib}/__pycache__/os.cpython-314.pyc",
                f"{lib}/encodings/__init__.py", f"{lib}/encodings/__pycache__/__init__.cpython-314.pyc",
                f"{lib}/json/decoder.py", f"{lib}/json/__pycache__/decoder.cpython-314.pyc"}
        got = {rel for rel, is_dir, _ in rules.walk(self.out) if not is_dir}
        self.assertEqual(got, want, "no tests, runner, .pth, wheels or pip.conf")
        self.assertEqual(Path(self.out, f"{lib}/json/__pycache__/decoder.cpython-314.pyc").read_bytes(),
                         b"json/decoder.pyc", "the bytecode of the zip as it is")
        self.assertEqual(os.stat(os.path.join(self.out, "bin/cpython")).st_mode & 0o777, 0o755)
        self.assertEqual(cli.needs("python", self.out), python.needs("314"))

    def test_a_member_outside_the_library_is_refused(self):
        for name in ("../escape.py", "/abs.py", "json//x.py", "json/./x.py"):
            with self.subTest(name=name), self.assertRaisesRegex(rules.Refused, "outside the library"):
                python.placed(name, "314")

    def test_a_library_without_the_bytecode_of_os_is_refused(self):
        src = built(os.path.join(self.dir.name, "src"), ["os.py", "encodings/__init__.py"])
        with self.assertRaisesRegex(rules.Refused, "os.cpython-314.pyc, which the python"):
            python.lay(src, self.out)

    def test_two_zips_name_no_one_library(self):
        src = built(os.path.join(self.dir.name, "src"))
        Path(src, "lib/python313.zip").write_bytes(b"")
        with self.assertRaisesRegex(rules.Refused, "2 standard library zips"):
            python.lay(src, self.out)
        self.assertFalse(os.path.exists(self.out))


if __name__ == "__main__":
    unittest.main()
