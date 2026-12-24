# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""cargo more than once in the process of rustc-test: the slot of the rustc
of one build (drive/slot.rs) held while cargo runs and empty after it, by
any end, its own tests run here; each build holds it, no static of cargo
is set once for good, and the two hooks are the same for every build."""

import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DRIVE = ROOT / "userland/nonos_rustc/drive"


class Slot(unittest.TestCase):
    def test_the_slot_holds_one_build_at_a_time_and_empties_after_each(self):
        with tempfile.TemporaryDirectory() as out:
            exe = Path(out) / "slot-test"
            subprocess.run(["rustc", "--edition", "2024", "--test", str(DRIVE / "slot.rs"), "-o", str(exe)],
                           cwd=ROOT, check=True, capture_output=True)
            ran = subprocess.run([str(exe), "--test-threads=4"], capture_output=True, text=True)
        self.assertEqual(ran.returncode, 0, ran.stdout + ran.stderr)
        self.assertIn("test result: ok. 4 passed; 0 failed", ran.stdout)

    def test_each_build_holds_the_slot_while_cargo_runs(self):
        lib = (DRIVE / "cargo_lib.rs").read_text()
        held = lib.index("let _held = cargo_rustc::RUSTC.hold(rustc)?;")
        self.assertLess(held, lib.index("compile(cfg, Shell::from_write("))
        self.assertNotIn("drop(_held)", lib)
        for name in ("cargo_lib.rs", "cargo_rustc.rs", "cargo_exec.rs"):
            text = (DRIVE / name).read_text()
            self.assertNotIn("OnceLock", text, name)
            self.assertNotIn(".set(", text, name)
        self.assertIn("pub static RUSTC: Slot<Rustc> = Slot::new();", (DRIVE / "cargo_rustc.rs").read_text())


if __name__ == "__main__":
    unittest.main()
