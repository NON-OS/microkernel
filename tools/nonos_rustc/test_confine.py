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
"""The confinement of the commands cargo gives rustc-test (drive/confine.rs,
ADR 0006, rustc page, T3): its own tests run here, and cargo in the process
(drive/cargo_rustc.rs, drive/cargo_exec.rs) refuses before rustc runs,
takes the sysroot from the toolchain alone and leaves no feature gate
open."""

import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DRIVE = ROOT / "userland/nonos_rustc/drive"


class Confine(unittest.TestCase):
    def test_the_confinement_holds_on_the_commands_of_a_build(self):
        with tempfile.TemporaryDirectory() as out:
            exe = Path(out) / "confine-test"
            subprocess.run(["rustc", "--edition", "2024", "--test", str(DRIVE / "confine.rs"), "-o", str(exe)],
                           cwd=ROOT, check=True, capture_output=True)
            ran = subprocess.run([str(exe)], capture_output=True, text=True)
        self.assertEqual(ran.returncode, 0, ran.stdout + ran.stderr)
        self.assertIn("test result: ok. 21 passed; 0 failed", ran.stdout)

    def test_a_command_is_held_before_rustc_runs(self):
        w = (DRIVE / "cargo_rustc.rs").read_text()
        order = ["cmd.get_program() != rustc.program.as_os_str()", "confine::env::env_set(&vars)",
                 "line.extend(cfg.host_flags.iter().cloned())", "line.append(&mut args);",
                 "confine::check(&line, own.as_deref(), &cfg.host_flags, &deps)",
                 'let mut argv = vec!["rustc".to_string(), confine::NO_FEATURES.to_string()];',
                 "let argv = line(rustc, cmd)?;", "compile::rustc(&rustc.cfg, &argv)"]
        at = [w.index(o) for o in order]
        self.assertEqual(at, sorted(at))
        self.assertEqual((w.count("compile::rustc("), w.count("NO_FEATURES")), (1, 1))
        exe = (DRIVE / "cargo_exec.rs").read_text()
        self.assertLess(exe.index("if !confine::probe(&args)"), exe.index("let (code, written) = run(&rustc, cmd)?;"))
        self.assertEqual(exe.count("run(&rustc, cmd)?"), 2)
        self.assertNotIn("std::process::Command", exe + w)

    def test_cargo_sees_no_variable_of_the_process_and_no_wrapper(self):
        lib = (DRIVE / "cargo_lib.rs").read_text()
        self.assertIn("gctx.set_env(env);", lib)
        self.assertIn("gctx.set_search_stop_path(krate);", lib)
        self.assertIn("JobsConfig::Integer(1)", lib)
        self.assertIn("let program = program::this(std::env::current_exe()", lib)
        self.assertNotIn("RUSTC_WRAPPER", lib)
        self.assertIn("PROBE.get_or_init(|| cargo_exec::probe);", lib)
        for name in ["config.rs", "steps.rs", "cargo_lib.rs", "cargo_rustc.rs", "compile.rs", "main.rs"]:
            self.assertNotIn("RUSTC_TEST_SYSROOT", (DRIVE / name).read_text(), name)
        self.assertFalse((DRIVE / "wrapper.rs").exists())
        env = (DRIVE / "confine_env.rs").read_text()
        self.assertIn('matches!(name, "RUSTC_TEST_SYSROOT" | "RUST_TARGET_PATH") || name.starts_with("LLD_")', env)
        self.assertNotIn("std::env", env)


if __name__ == "__main__":
    unittest.main()
