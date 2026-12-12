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
ADR 0006, rustc page, T3): its own tests run here, and the wrapper
(drive/wrapper.rs) refuses before rustc runs, takes its sysroot from argv
alone and leaves no feature gate open."""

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
        self.assertIn("test result: ok. 11 passed; 0 failed", ran.stdout)

    def test_the_wrapper_refuses_before_rustc_runs(self):
        w = (DRIVE / "wrapper.rs").read_text()
        order = ["confine::env::check(&names)", "return refused(&why);", "std::env::remove_var(name)",
                 "Config::for_wrapper(args.first()", "argv.extend(cfg.host_flags",
                 "let line = &argv[", "confine::check(line, own.as_deref(), &cfg.host_flags, &deps)",
                 "return refused(&why);\n    }\n    argv.push(confine::NO_FEATURES.to_string());",
                 "match compile::rustc(&cfg, &argv)"]
        at = [w.index(o) for o in order]
        self.assertEqual(at, sorted(at))
        self.assertEqual((w.count("compile::rustc("), w.count("NO_FEATURES")), (1, 2))
        main = (DRIVE / "main.rs").read_text()
        self.assertIn("Some(prog) if confine::env::is_wrapper(prog) => wrapper::run(&args[1..]),", main)
        self.assertNotIn("fn as_wrapper", (DRIVE / "compile.rs").read_text())

    def test_no_sysroot_or_flag_of_the_wrapper_comes_from_a_variable(self):
        config = (DRIVE / "config.rs").read_text()
        self.assertNotIn("RUSTC_TEST_HOST_FLAGS", config)
        wrapper_cfg = config[config.index("pub fn for_wrapper("):config.index("pub fn with_toolchain(")]
        self.assertIn("crate::confine::env::sysroot(prog)", wrapper_cfg)
        self.assertNotIn("var(", wrapper_cfg)
        self.assertNotIn("std::env", wrapper_cfg)
        for name in ["config.rs", "steps.rs", "wrapper.rs", "compile.rs", "main.rs"]:
            self.assertNotIn("RUSTC_TEST_SYSROOT", (DRIVE / name).read_text(), name)
        env = (DRIVE / "confine_env.rs").read_text()
        self.assertIn('matches!(name, "RUSTC_TEST_SYSROOT" | "RUST_TARGET_PATH") || name.starts_with("LLD_")', env)
        self.assertNotIn("std::env", env)
        steps = (DRIVE / "steps.rs").read_text()
        self.assertIn('std::path::absolute(root.join("bin/rustc"))', steps)
        self.assertIn('.env("RUSTC", rustc)', steps)


if __name__ == "__main__":
    unittest.main()
