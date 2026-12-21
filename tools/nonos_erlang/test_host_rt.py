# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The compiler-rt archive the Erlang of the build machine links
(userland/nonos_erlang/host_rt.sh): NONOS_RT when set, else the one of
clang, else, with the source of the pinned LLVM given and clang holding
none, the one made from it by tools/nonos_builtins/build.sh, once. With
no source either, the path clang names is printed, which host.sh refuses.
Each guard fails under its planted revert."""

import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

PART = Path(__file__).resolve().parents[2] / "userland" / "nonos_erlang" / "host_rt.sh"
CLANG = '#!/bin/sh\necho "$FAKE_RT"\n'
BUILD = '#!/bin/sh\necho "$1 $2 $3" >> "$LOG"\n: > "$3"\n'
PLANTS = {
    "NONOS_RT passed over": ('if [ -n "${NONOS_RT:-}" ]; then', "if false; then"),
    "the source never built": ('[ -d "${NONOS_COMPILER_RT_BUILTINS:-}" ]', "false"),
    "the archive built on every call": ('[ -f "$rt" ] || (', "true && ("),
}


class HostRt(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.tmp)
        for path, text in ((self.tmp / "bin" / "clang", CLANG),
                           (self.tmp / "root" / "tools" / "nonos_builtins" / "build.sh", BUILD)):
            path.parent.mkdir(parents=True)
            path.write_text(text)
            path.chmod(0o755)
        (self.tmp / "src").mkdir()
        self.log = self.tmp / "log"

    def rt(self, text, **env):
        part = self.tmp / "host_rt.sh"
        part.write_text(text)
        base = {"PATH": f"{self.tmp / 'bin'}:{os.environ['PATH']}", "ROOT": str(self.tmp / "root"),
                "LOG": str(self.log), "FAKE_RT": str(self.tmp / "none.a")}
        out = subprocess.run(["bash", "-c", 'source "$1"; host_rt "$2"', "-", part, self.tmp / "host"],
                             env={**base, **env}, capture_output=True, text=True, check=True)
        return out.stdout.strip()

    def each(self, text):
        src = {"NONOS_COMPILER_RT_BUILTINS": str(self.tmp / "src")}
        if self.log.exists():
            self.log.unlink()
        shutil.rmtree(self.tmp / "host", ignore_errors=True)
        got = [self.rt(text, NONOS_RT="/given.a", **src), self.rt(text), self.rt(text, **src),
               self.rt(text, **src)]
        return got + [self.log.read_text() if self.log.exists() else ""]

    def test_nonos_rt_wins(self):
        self.assertEqual(self.each(PART.read_text())[0], "/given.a")

    def test_no_source_prints_the_path_clang_names(self):
        self.assertEqual(self.each(PART.read_text())[1], str(self.tmp / "none.a"))

    def test_the_source_is_built_once_into_the_host(self):
        got = self.each(PART.read_text())
        archive = str(self.tmp / "host" / "rt" / "libclang_rt.builtins.a")
        self.assertEqual(got[2:4], [archive, archive])
        self.assertEqual(got[4], f"{self.tmp / 'src'} {os.uname().machine} {archive}\n")

    def test_each_planted_revert_is_caught(self):
        text = PART.read_text()
        held = self.each(text)
        for name, (now, before) in PLANTS.items():
            self.assertEqual(text.count(now), 1, now)
            self.assertNotEqual(self.each(text.replace(now, before)), held, f"{name} was not caught")


if __name__ == "__main__":
    unittest.main()
