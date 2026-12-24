# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""cargo in the process of rustc-test (userland/nonos_rustc/cargo.md): the
streams of one call of rustc on files and put back (drive/streams.rs), a
panic of the compiler turned into an exit code before it reaches them, the
one question of a build script rustc-test answers, patches 0005 and
0009, and the check of test/host.sh that nothing starts rustc or cargo."""

import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RUSTC = ROOT / "userland/nonos_rustc"
DRIVE = RUSTC / "drive"
PATCH = RUSTC / "patches/0005-rustc-probes-in-process-for-a-host-with-no-children.patch"
SPAWN = RUSTC / "patches/0009-build-scripts-by-posix-spawn-for-a-host-with-no-fork.patch"


class Cargo(unittest.TestCase):
    def test_the_streams_of_a_call_go_to_files_and_come_back(self):
        with tempfile.TemporaryDirectory() as out:
            exe = Path(out) / "streams-test"
            subprocess.run(["rustc", "--edition", "2024", "--test", str(DRIVE / "streams.rs"), "-o", str(exe)],
                           cwd=ROOT, check=True, capture_output=True)
            ran = subprocess.run([str(exe), "--test-threads=1"], capture_output=True, text=True)
        self.assertEqual(ran.returncode, 0, ran.stdout + ran.stderr)
        self.assertIn("test result: ok. 7 passed; 0 failed", ran.stdout)

    def test_a_panic_of_the_compiler_is_an_exit_code(self):
        compile_rs = (DRIVE / "compile.rs").read_text()
        self.assertIn("std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).unwrap_or(ICE)", compile_rs)
        self.assertEqual(compile_rs.count("rustc_driver::run_compiler("), 1)
        self.assertIn("const ICE: i32 = 101;", compile_rs)
        self.assertIn('argv.insert(1.min(argv.len()), format!("--sysroot={}", root.display()));', compile_rs)
        self.assertNotIn('starts_with("--sysroot=")', compile_rs)

    def test_rustc_test_answers_version_alone(self):
        main = (DRIVE / "main.rs").read_text()
        self.assertIn('[_, flag] if flag == "--version" => match compile::version() {', main)
        self.assertIn('driver(&["rustc".to_string(), "--version".to_string()])', (DRIVE / "compile.rs").read_text())

    def test_cargo_does_not_start_where_the_process_could_steer_it(self):
        lib = (DRIVE / "cargo_lib.rs").read_text()
        held = ["confine::env::check(&names)?;", "names.iter().find(|n| STEERING.contains(&n.as_str()))",
                "let program = program::this(std::env::current_exe()"]
        self.assertEqual([lib.index(h) for h in held], sorted(lib.index(h) for h in held))
        gctx = ["gctx.configure(", "gctx.jobserver_from_env().is_some()",
                "gctx.cli_unstable().build_std.is_some()", "Workspace::new("]
        self.assertEqual([lib.index(g) for g in gctx], sorted(lib.index(g) for g in gctx))
        rustc = (DRIVE / "cargo_rustc.rs").read_text()
        self.assertLess(rustc.index("let _one = ONE_CALL.lock()"), rustc.index("std::env::set_current_dir(dir)?"))
        for name in ["__CARGO_TEST_ROOT", "RUSTC_ICE", "RUSTC_OVERRIDE_VERSION_STRING", "RUSTC_LOG"]:
            self.assertIn(f'"{name}"', lib[lib.index("const STEERING"):lib.index("pub const LOG")])
        main = (DRIVE / "main.rs").read_text()
        self.assertLess(main.index("streams::standard_open().is_err()"), main.index("std::env::args()"))
        self.assertLess(main.index('std::env::var_os("CARGO_PKG_NAME").is_some()'), main.index("runner::main(&args)"))

    def test_cargo_runs_as_a_library_and_is_not_carried(self):
        carry = (RUSTC / "carry.sh").read_text()
        self.assertNotIn("bin/cargo", carry)
        self.assertNotIn("cargo-nightly", carry)
        self.assertNotIn('cargo="', (RUSTC / "build.sh").read_text())

    def test_rust_lld_is_written_beside_the_carried_toolchain_not_in_it(self):
        # ld.lld runs in rustc-test: a carried rust-lld is bytes no NONOS
        # run reads, in an image bound by the loader span.
        carry = (RUSTC / "carry.sh").read_text()
        self.assertIn('llvm-strip -o "$LLD" "$ALL/$lld"', carry)
        self.assertNotIn('"$OUT/$lld"', carry)
        self.assertNotIn("/bin", carry[carry.index('mkdir -p "$OUT'):carry.index("llvm-strip")])
        self.assertIn('"$OUT/rust.native" "$OUT/bin/rust-lld"', (RUSTC / "build.sh").read_text())

    def test_the_start_object_is_built_offline_against_the_core_of_the_build(self):
        # A build of core resolves the crates of the library workspace, and
        # the sandbox of the build has no network. x.py built core for the
        # target by name, which a target given as a path refuses (E0461).
        carry = (RUSTC / "carry.sh").read_text()
        self.assertNotIn("-Zbuild-std", carry)
        built = carry.index('"$B/x86_64-unknown-linux-gnu/stage1/bin/rustc" -Zunstable-options')
        self.assertLess(carry.index('"$B"/dist/rust-std-nightly-$TARGET.tar.*'), built)
        self.assertLess(carry.index('cp "$ROOT/userland/$TARGET.json" "$ALL/lib/rustlib/$TARGET/target.json"'), built)
        line = carry[built:carry.index('rm -rf "$ALL"')]
        self.assertIn('--sysroot "$ALL" --target "$TARGET" \\', line)
        self.assertIn('"$ROOT/toolchain/nonos-rt/src/lib.rs" --emit "obj=', carry[built:])

    def test_rustc_test_links_rustc_driver_and_the_build_machine_proc_macros(self):
        build = (RUSTC / "build.sh").read_text()
        block = build[build.index("TOOLS=("):build.index('RUSTC_TEST_PACK="$OUT/rustc-test.pack" "$B')]
        with tempfile.TemporaryDirectory() as b:
            gnu = Path(b) / "x86_64-unknown-linux-gnu"
            for lib in ("stage2-tools/x86_64-unknown-linux-musl/release/deps/libcargo-1.rlib",
                        "stage2-tools/x86_64-unknown-linux-musl/release/deps/libcargo_util-2.rlib", "stage2-tools/x86_64-unknown-linux-musl/release/deps/libflate2-6.rlib",
                        "stage1-rustc/x86_64-unknown-linux-musl/release/deps/librustc_driver-3.rlib", "stage1-rustc/x86_64-unknown-linux-musl/release/deps/librustc_codegen_ssa-7.rlib",
                        "stage1-rustc/release/deps/librustc_macros-4.so",
                        "stage0-rustc/x86_64-unknown-linux-gnu/release/deps/librustc_driver-5.rlib"):
                (gnu / lib).parent.mkdir(parents=True, exist_ok=True)
                (gnu / lib).touch()
            script = f'fail() {{ echo "fail: $*"; exit 1; }}\nB={b}\nLINK=()\n{block}printf "%s\\n" "${{LINK[@]}}"'
            link = subprocess.run(["bash", "-c", script], capture_output=True, text=True, check=True).stdout.split()
        self.assertIn(f"dependency={gnu}/stage1-rustc/release/deps", link)
        self.assertIn(f"flate2={gnu}/stage2-tools/x86_64-unknown-linux-musl/release/deps/libflate2-6.rlib", link)
        self.assertIn(f"dependency={gnu}/stage2-tools/release/deps", link)
        # Runs 9 and 10: the sysroot of rustc-dev holds rmeta alone, so each crate main.rs names is an rlib.
        for name in [n[13:-1] for n in (RUSTC / "drive/main.rs").read_text().splitlines() if n.startswith("extern crate ")]:
            self.assertTrue(any(a.startswith(f"{name}={gnu}/stage") and "-musl/release/deps/lib" in a for a in link), name)
        self.assertIn(f"dependency={gnu}/stage1-rustc/x86_64-unknown-linux-musl/release/deps", link)

    def test_patch_0005_routes_both_probes_to_the_hook(self):
        patch = PATCH.read_text()
        self.assertIn("-            let output = cmd.output()?;\n+            let output = probe_output(cmd)?;", patch)
        self.assertIn("+        let output = crate::util::rustc::probe_exec_with_output(&process)", patch)
        self.assertIn("+        Some(probe) => probe(cmd),\n+        None => cmd.output(),", patch)

    def test_a_build_script_starts_with_no_hook_of_the_jobserver(self):
        # The pre_exec hook of the jobserver turns std from posix_spawn to
        # fork, whose first call, a SOCK_SEQPACKET pair, the NONOS C
        # library refuses ESOCKTNOSUPPORT.
        patch = SPAWN.read_text()
        self.assertIn("-        .inherit_jobserver(&build_runner.jobserver);", patch)
        self.assertIn("+    if SPAWN_WITHOUT_FORK.get().is_none() {\n"
                      "+        cmd.inherit_jobserver(&build_runner.jobserver);\n+    }", patch)
        self.assertIn("+pub use self::custom_build::SPAWN_WITHOUT_FORK;", patch)
        lib = (DRIVE / "cargo_lib.rs").read_text()
        flag = lib.index("cargo::core::compiler::SPAWN_WITHOUT_FORK.get_or_init(|| ());")
        self.assertLess(flag, lib.index("compile(cfg, Shell::from_write("))

    def test_the_reference_fails_when_rustc_or_cargo_starts(self):
        host = (RUSTC / "test/host.sh").read_text()
        self.assertIn('for p in rustc cargo; do', host)
        self.assertIn('PATH="$MARK:$PATH"', host)
        self.assertIn('[ ! -e "$MARK/started" ] || {', host)
        self.assertNotIn("RUSTC_TEST_CARGO", host)


if __name__ == "__main__":
    unittest.main()
