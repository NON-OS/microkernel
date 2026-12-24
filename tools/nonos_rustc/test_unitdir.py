# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A build script rooted at its unit directory (ADR 0006, side child page):
the rule of the unit, the check of what cargo left in it, the copy of the
sources and the target directory of a build, each run by its own tests
here; patch 0010 calls the hook as the last thing before the start, and
rustc-test sets it, builds below the child tree of the run and pins the
build directory there; host.sh applies every patch of cargo."""

import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RUSTC = ROOT / "userland/nonos_rustc"
DRIVE = RUSTC / "drive"
HOOK = RUSTC / "patches/0010-build-scripts-rooted-at-their-unit-for-a-rooted-host.patch"


def run_tests(root, mods, passed):
    """`rustc --test` of a root holding `mods` of drive/, then its run."""
    with tempfile.TemporaryDirectory() as out:
        src = Path(out) / "root.rs"
        src.write_text("".join(f'#[path = "{DRIVE / m}.rs"]\nmod {m};\n' for m in mods))
        exe = Path(out) / "t"
        subprocess.run(["rustc", "--edition", "2024", "--test", str(src if root is None else DRIVE / root),
                        "-o", str(exe)], cwd=ROOT, check=True, capture_output=True)
        ran = subprocess.run([str(exe), "--test-threads=4"], capture_output=True, text=True)
    return ran, f"test result: ok. {passed} passed; 0 failed"


class UnitDir(unittest.TestCase):
    def check(self, root, mods, passed):
        ran, want = run_tests(root, mods, passed)
        self.assertEqual(ran.returncode, 0, ran.stdout + ran.stderr)
        self.assertIn(want, ran.stdout)

    def test_the_rule_and_the_target_directory(self):
        self.check(None, ["unit_rule", "unit_plan", "cargo_target"], 12)

    def test_the_copy_of_the_sources(self):
        self.check(None, ["unit_walk", "unit_copy"], 5)

    def test_what_cargo_leaves_in_a_unit(self):
        self.check("unit_fresh.rs", [], 1)

    def test_patch_0010_calls_the_hook_last_before_the_start(self):
        patch = HOOK.read_text()
        call = ("         let timestamp = paths::set_invocation_time(&script_run_dir)?;\n"
                "+        if let Some(root) = BUILD_SCRIPT_ROOT.get() {\n"
                "+            root(&mut cmd, &script_out_dir, &pkg_root)?;\n"
                "+        }\n"
                "         let prefix = format!(")
        self.assertIn(call, patch)
        self.assertEqual(patch.count("BUILD_SCRIPT_ROOT.get()"), 1)
        self.assertIn("+pub use self::custom_build::BUILD_SCRIPT_ROOT;", patch)
        # Applied to the pinned source, the call sits after the DEP_ loop
        # and add_plugin_deps, and nothing but the stamp and the start
        # line touch the step to exec_with_streaming.
        hunk = patch[patch.index("@@ -593,6 +603,9 @@"):]
        self.assertIn("         state.running(&cmd);\n", hunk.split("+        if let")[0])
        self.assertEqual([l for l in patch.splitlines() if l.startswith("-") and not l.startswith("---")], [])

    def test_rustc_test_sets_the_hook_and_builds_below_the_child_tree(self):
        lib = (DRIVE / "cargo_lib.rs").read_text()
        hook = lib.index("cargo::core::compiler::BUILD_SCRIPT_ROOT.get_or_init(|| unit_root::root);")
        self.assertLess(lib.index("let _held = cargo_rustc::RUSTC.hold(rustc)?;"), hook)
        made = lib.index("cargo_target::make(&made)?;")
        self.assertLess(lib.index("let _held = cargo_rustc::RUSTC.hold(rustc)?;"), made)
        self.assertLess(made, hook)
        self.assertIn("let pin = [cargo_target::pin(&target_dir)];", lib)
        self.assertIn("&Some(target_dir), &[], &pin)?;", lib)
        steps = (DRIVE / "steps.rs").read_text()
        self.assertIn('cargo_lib::build(cfg, work, Path::new("work/rg"), "rg")', steps)
        self.assertIn('cargo_target::place(work, "rg")?.dir', steps)
        self.assertNotIn("out/rg", steps)
        root = (DRIVE / "unit_root.rs").read_text()
        self.assertIn("let Some(rustc) = RUSTC.get() else {", root)
        self.assertLess(root.index("unit_plan::plan(&u, &vars)"), root.index("unit_copy::copy(pkg_root, &u)"))
        self.assertLess(root.index("unit_fresh::fresh(&u)"), root.index("unit_copy::copy(pkg_root, &u)"))

    def test_host_applies_every_patch_of_cargo_in_order(self):
        host = (RUSTC / "test/host.sh").read_text()
        names = [p.name for p in sorted((RUSTC / "patches").glob("00*.patch"))
                 if "src/tools/cargo/" in p.read_text()]
        self.assertEqual(names, [n for n in names if n in host])
        self.assertLess(host.index(names[0]), host.index(names[-1]))
        self.assertIn(HOOK.name, host)


if __name__ == "__main__":
    unittest.main()
