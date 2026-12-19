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
"""rustc on NONOS links in rustc-test, by ld.lld linked in, as a local
build starts no process (drive/link.rs, patch 0004): the command check
runs here, and the hook is set before rustc runs and built only for NONOS."""

import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RUSTC = ROOT / "userland/nonos_rustc"
DRIVE = RUSTC / "drive"


class LinkInProcess(unittest.TestCase):
    def test_only_a_rust_lld_command_is_answered(self):
        with tempfile.TemporaryDirectory() as out:
            exe = Path(out) / "link-args-test"
            subprocess.run(["rustc", "--edition", "2024", "--test", str(DRIVE / "link_args.rs"), "-o", str(exe)],
                           cwd=ROOT, check=True, capture_output=True)
            ran = subprocess.run([str(exe)], capture_output=True, text=True)
        self.assertEqual(ran.returncode, 0, ran.stdout + ran.stderr)
        self.assertIn("test result: ok. 4 passed; 0 failed", ran.stdout)

    def test_the_patch_answers_a_link_before_any_child_starts(self):
        patch = (RUSTC / "patches/0004-link-in-process-for-a-host-with-no-children.patch").read_text()
        hook = patch.index("+    if let Some(link) = LINK_IN_PROCESS.get() {")
        self.assertLess(hook, patch.index(" // When attempting to spawn the linker"))
        self.assertIn("+        return output;", patch[hook:])

    def test_rustc_test_sets_the_hook_before_rustc_runs(self):
        compile_rs = (DRIVE / "compile.rs").read_text()
        body = compile_rs[compile_rs.index("pub fn rustc("):]
        self.assertLess(body.index("#[cfg(link_in_process)]\n    crate::link::install();"),
                        body.index("rustc_driver::run_compiler("))
        self.assertIn("    let _ = rustc_codegen_ssa::back::link::LINK_IN_PROCESS.set(link);",
                      (DRIVE / "link.rs").read_text())

    def test_lld_runs_only_while_it_says_it_can(self):
        body = (DRIVE / "link.rs").read_text()
        body = body[body.index("fn link(cmd: &Command)"):]
        gate = body.index("if !LLD_CAN_RUN.load(Ordering::Acquire) {\n        return Err(")
        call = body.index("rustc_test_lld(\n")
        self.assertLess(gate, call)
        self.assertLess(call, body.index("LLD_CAN_RUN.store(again, Ordering::Release);"))

    def test_a_fatal_error_of_lld_returns_with_its_message(self):
        shim = (DRIVE / "lld.cpp").read_text()
        on = shim.index("llvm::CrashRecoveryContext::Enable();")
        self.assertLess(on, shim.index("lld::lldMain("))
        self.assertLess(shim.index("lld::lldMain("), shim.index("llvm::CrashRecoveryContext::Disable();"))
        self.assertIn(") noexcept {", shim)

    def test_a_tree_patched_before_a_new_patch_is_unpacked_again(self):
        build = (RUSTC / "build.sh").read_text()
        stamp = 'PATCHED="$(cat "$HERE"/patches/*.patch | sha256sum | cut -c1-64)"'
        self.assertLess(build.index(stamp), build.index('[ "$(cat "$SRC/.nonos-patched")" != "$PATCHED" ]'))
        self.assertIn('echo "$PATCHED" > "$SRC/.nonos-patched"', build)
        self.assertNotIn('touch "$SRC/.nonos-patched"', build)

    def test_only_the_nonos_build_takes_the_hook(self):
        build = (RUSTC / "build.sh").read_text()
        line = build[build.index('"$B/x86_64-unknown-linux-gnu/stage1/bin/rustc"'):build.index('-o "$OUT/rustc-test.full"')]
        self.assertIn('"${LINK[@]}"', line)
        self.assertIn("LINK=(--cfg link_in_process ", build)
        self.assertIn("-l static=lldELF", build)
        self.assertNotIn("link_in_process", (RUSTC / "test/host.sh").read_text())

    def test_lld_finds_the_llvm_of_the_source_not_one_of_the_build_machine(self):
        # A hint alone lost to the llvm-config on the PATH of a Nix build.
        patch = (RUSTC / "patches/0006-lld-against-the-llvm-of-the-source.patch").read_text()
        added = patch.index('+            .define("LLVM_DIR", &llvm_cmake_dir)')
        self.assertLess(added, patch.index('             .define("LLVM_CMAKE_DIR", llvm_cmake_dir)'))

    def test_the_compiler_crates_take_a_metadata_cargo_does_not(self):
        # Run 8 of the build: once_cell and memchr of rustc_driver and of
        # cargo under one crate id, refused as colliding in rustc-test.
        patch = (RUSTC / "patches/0007-compiler-crates-apart-from-cargo-for-one-host.patch").read_text()
        added = patch.index('+            Mode::Rustc => metadata.push_str("rustc"),')
        self.assertLess(patch.index('             Mode::ToolRustcPrivate => metadata.push_str("tool-rustc"),'), added)
        self.assertLess(added, patch.index("             _ => {}"))

    def test_a_failed_build_shows_the_step_the_error_and_where(self):
        build = (RUSTC / "build.sh").read_text()
        failed = build[build.index('> "$OUT/x.log" 2>&1 || {'):build.index('fail "x.py dist"')]
        pattern = failed[failed.index("grep -nE '") + 10:]
        pattern = pattern[:pattern.index("'")]
        log = ("Building stage1 library artifacts\n"
               "error: strict provenance disallows casting integer `i64` to pointer `*mut u8`\n"
               "  --> std/src/sys/alloc/nonos.rs:25:42\n"
               "   |\n"
               "warning: unused variable\n")
        shown = subprocess.run(["grep", "-nE", pattern], input=log, capture_output=True,
                               text=True, check=True).stdout
        self.assertIn("1:Building stage1", shown)
        self.assertIn("2:error: strict provenance", shown)
        self.assertIn("3:  --> std/src/sys/alloc/nonos.rs:25:42", shown)
        self.assertNotIn("warning", shown)


if __name__ == "__main__":
    unittest.main()
