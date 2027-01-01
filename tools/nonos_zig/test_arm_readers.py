# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""std/check-built.sh over programs for aarch64: a clean one is kept, and one
that traps by itself, one with a relocation other than a relative one and one
for a machine the C library has no port for are each refused. The build
script refuses a machine or a kind it has no build for before it fetches
anything."""

import os
import subprocess
import tempfile
import unittest

from nonos_lua.test_readers import MISSING, ROOT

STD = os.path.join(ROOT, "userland", "nonos_zig", "std")
TRAP = 'register long r __asm__("x0") = n; __asm__ volatile("svc 0" : "+r"(r) : : "memory"); return r;'
SOURCES = {
    "libc": "long sys(long n) { " + TRAP + " }\n",
    "crt1": "int main(void); long sys(long); void _start(void) { sys(main()); for (;;) ; }\n",
    "crti": "",
    "crtn": "",
    "clean": "long sys(long); int main(void) { return (int)sys(39); }\n",
    "trap": "static long own(long n) { " + TRAP + " } int main(void) { return (int)own(39); }\n",
    # An indirect function: its address is known only once its chooser ran.
    "chosen": "__asm__(\".globl late\\n.type late, %gnu_indirect_function\\nlate: ret\");\n"
              "long sys(long); int late(void); int main(void) { return (int)sys(39) + late(); }\n",
}


def build(root, arch, name):
    """`name` linked for `arch` as a static PIE over a sysroot of its own, and
    that sysroot."""
    lib = os.path.join(root, arch, "lib")
    os.makedirs(lib, exist_ok=True)

    def run(*argv):
        subprocess.run(argv, check=True, capture_output=True, text=True)

    for unit in ("libc", "crt1", "crti", "crtn", name):
        src = os.path.join(lib, unit + ".c")
        with open(src, "w") as f:
            f.write(SOURCES[unit] if arch == "aarch64" else "void _start(void) {}\n" if unit == name else "")
        run("clang", f"--target={arch}-linux-musl", "-ffreestanding", "-fPIE", "-O1", "-c", src,
            "-o", src[:-2] + ".o")
    run("llvm-ar", "rcs", os.path.join(lib, "libc.a"), os.path.join(lib, "libc.o"))
    out = os.path.join(root, arch, name)
    start = [os.path.join(lib, "crt1.o")] if arch == "aarch64" else []
    run("ld.lld", "-static", "-pie", "--no-dynamic-linker", *start,
        os.path.join(lib, name + ".o"), os.path.join(lib, "libc.a"), "-o", out)
    return out, os.path.join(root, arch)


@unittest.skipIf(MISSING, f"needs {', '.join(MISSING)} on PATH")
class ArmReaders(unittest.TestCase):
    def judge(self, arch, name):
        with tempfile.TemporaryDirectory() as root:
            program, sysroot = build(root, arch, name)
            p = subprocess.run(["bash", os.path.join(STD, "check-built.sh"), program, sysroot],
                               capture_output=True, text=True)
            return p.returncode, p.stdout + p.stderr

    def test_a_clean_program_is_kept(self):
        code, out = self.judge("aarch64", "clean")
        self.assertEqual(code, 0, out)
        self.assertIn("is a static PIE, 1 functions trap, all in the C library", out)

    def test_a_trap_of_its_own_is_refused(self):
        code, out = self.judge("aarch64", "trap")
        self.assertEqual(code, 1, out)
        self.assertIn("traps outside the NONOS C library: main", out)

    def test_a_relocation_the_start_code_cannot_apply_is_refused(self):
        code, out = self.judge("aarch64", "chosen")
        self.assertEqual(code, 1, out)
        self.assertIn("relocations other than relative ones", out)
        self.assertIn("R_AARCH64_IRELATIVE", out)

    def test_a_machine_with_no_port_is_refused(self):
        code, out = self.judge("riscv64", "clean")
        self.assertEqual(code, 1, out)
        self.assertIn("for a machine with no port: RISC-V", out)


@unittest.skipIf(MISSING, f"needs {', '.join(MISSING)} on PATH")
class Layout(unittest.TestCase):
    def test_the_start_files_are_for_the_machine_named(self):
        for args, machine in ((("aarch64",), "AArch64"), ((), "X86-64")):
            with tempfile.TemporaryDirectory() as root:
                _, sysroot = build(root, "aarch64", "clean")
                os.makedirs(os.path.join(sysroot, "include"))
                out = os.path.join(root, "out")
                subprocess.run(["bash", os.path.join(STD, "..", "libc-layout.sh"), out, sysroot, *args], check=True)
                for name in ("crtbeginS", "crtendS"):
                    head = subprocess.run(["llvm-readelf", "-h", os.path.join(out, "gcc", name + ".o")],
                                          check=True, capture_output=True, text=True).stdout
                    self.assertRegex(head, rf"Machine: .*{machine}")


class BuildRefuses(unittest.TestCase):
    def test_an_unknown_machine_or_a_reference_for_another(self):
        for kind, arch in (("nonos", "riscv64"), ("linux", "aarch64")):
            with tempfile.TemporaryDirectory() as out:
                p = subprocess.run(["bash", os.path.join(STD, "build.sh"), out, kind, arch],
                                   capture_output=True, text=True)
                self.assertEqual(p.returncode, 2, p.stderr)
                self.assertIn(f"no {kind} build for {arch}", p.stderr)


if __name__ == "__main__":
    unittest.main()
