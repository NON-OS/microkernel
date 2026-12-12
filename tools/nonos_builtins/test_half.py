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
"""The half float routines of the builtins archive take and give _Float16
where clang passes it: build.sh makes the archive as tools/nix/capsules.nix
does, probe.c is linked with it alone, run on x86_64 (and on aarch64 where
qemu-aarch64 is here), and on both the four routines are read for the
register they take the half float from or give it in.

Needs clang, ld.lld, llvm-ar, llvm-objdump and NONOS_COMPILER_RT_BUILTINS,
the lib/builtins of the pinned compiler-rt source, which the shell of the
flake sets (tools/nix/shell.nix)."""

import os
import platform
import re
import shutil
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
BUILTINS = os.environ.get("NONOS_COMPILER_RT_BUILTINS", "")
TOOLS = ("clang", "ld.lld", "llvm-ar", "llvm-objdump")
READY = os.path.isfile(os.path.join(BUILTINS, "CMakeLists.txt")) and all(map(shutil.which, TOOLS))
ROUTINES = ("__extendhfsf2", "__extendhfdf2", "__truncsfhf2", "__truncdfhf2")
# Where each routine takes (extend) or gives (trunc) the half float: the
# register that must hold it, and the general register a uint16_t half float
# travels in, which must not appear. On x86_64 a trunc of either ABI uses
# general registers, and only the _Float16 one writes %xmm0 (AT&T order).
WANT = {
    ("x86_64", "extend"): (r"%xmm0\b", r"%[re]?di\b"),
    ("x86_64", "trunc"): (r",\s*%xmm0\b", None),
    ("aarch64", "extend"): (r"\b[hs]0\b", r"\b[wx]0\b"),
    ("aarch64", "trunc"): (r"\b[hs]0,", r"\b[wx]0\b"),
}
DONE = "probe: 131110 checks, 0 wrong"


def body(objdump, name):
    m = re.search(r"^[0-9a-f]+ <" + re.escape(name) + r">:\n(.*?)(?:\n\n|\Z)", objdump, re.S | re.M)
    return m.group(1) if m else ""


@unittest.skipUnless(READY, "needs NONOS_COMPILER_RT_BUILTINS and " + ", ".join(TOOLS))
class HalfFloat(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.probe = {}
        for arch in ("x86_64", "aarch64"):
            work = os.path.join(cls.tmp.name, arch)
            os.makedirs(work)
            archive = os.path.join(work, "libclang_rt.builtins.a")
            subprocess.run(["bash", os.path.join(HERE, "build.sh"), BUILTINS, arch, archive],
                           cwd=work, check=True, capture_output=True)
            exe = os.path.join(work, "probe")
            subprocess.run(["clang", f"--target={arch}-unknown-linux-musl", "-ffreestanding",
                            "-fno-builtin", "-nostdlib", "-static", "-O2", "-fuse-ld=lld",
                            os.path.join(HERE, "probe.c"), archive, "-o", exe],
                           check=True, capture_output=True)
            cls.probe[arch] = exe

    @classmethod
    def tearDownClass(cls):
        cls.tmp.cleanup()

    def registers(self, arch):
        listing = subprocess.run(["llvm-objdump", "-d", "--no-show-raw-insn", self.probe[arch]],
                                 check=True, capture_output=True, text=True).stdout
        for name in ROUTINES:
            code = body(listing, name)
            self.assertTrue(code, f"{arch}: {name} not linked")
            want, never = WANT[arch, "trunc" if name.startswith("__trunc") else "extend"]
            self.assertRegex(code, want, f"{arch}: {name} misses the half float register")
            if never:
                self.assertNotRegex(code, never, f"{arch}: {name} passes it in a general register")

    def run_probe(self, cmd):
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=120)
        self.assertEqual(r.stdout.strip().splitlines()[-1:], [DONE], r.stdout[-2000:])
        self.assertEqual(r.returncode, 0)

    def test_x86_64_registers(self):
        self.registers("x86_64")

    def test_aarch64_registers(self):
        self.registers("aarch64")

    @unittest.skipUnless(platform.system() == "Linux" and platform.machine() == "x86_64",
                         "runs x86_64 Linux code")
    def test_x86_64_probe(self):
        self.run_probe([self.probe["x86_64"]])

    @unittest.skipUnless(shutil.which("qemu-aarch64") or platform.machine() == "aarch64",
                         "runs aarch64 Linux code: on aarch64, or with qemu-aarch64")
    def test_aarch64_probe(self):
        native = platform.machine() == "aarch64"
        self.run_probe(([] if native else ["qemu-aarch64"]) + [self.probe["aarch64"]])


class Rule(unittest.TestCase):
    def test_nix_runs_this_rule(self):
        with open(os.path.join(ROOT, "tools/nix/capsules.nix")) as f:
            nix = f.read()
        rule = nix[nix.index("linuxBuiltins = "):][:1200]
        self.assertRegex(rule, r"/tools/nonos_builtins/build\.sh \$b x86_64 \$out/")

    def test_rule_asks_for_float16(self):
        with open(os.path.join(HERE, "build.sh")) as f:
            self.assertRegex(f.read(), r"(?m)^\s+-DCOMPILER_RT_HAS_FLOAT16 \\$")
