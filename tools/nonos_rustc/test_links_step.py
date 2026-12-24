# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""run.links, step L4 of the links of ADR 0006 in rustc-test
(drive/links.rs): the last step, carried with its fixture crate, which
builds a second time in the process; the tool tries the link of the build
script while the script waits for it; the refusals are held on the NONOS
user target alone, and the steps file starts the step again alone."""

import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RUSTC = ROOT / "userland/nonos_rustc"


class LinksStep(unittest.TestCase):
    def test_the_step_is_last_and_its_fixture_is_carried(self):
        steps = (RUSTC / "drive/steps.rs").read_text()
        self.assertIn("const STEPS: [(&str, Step); 10] = [", steps)
        self.assertTrue(steps.index('("run.links", links::step),') > steps.index('("rg.count"'))
        self.assertIn('"fixture", "links")', (ROOT / "tools/nonos_rustc/pack.py").read_text())
        for name in ("Cargo.toml", "Cargo.lock", "build.rs", "src/main.rs"):
            self.assertTrue((RUSTC / "test/links" / name).is_file(), name)
        self.assertIn('name = "links"\nversion = "0.1.0"', (RUSTC / "test/links/Cargo.lock").read_text())

    def test_the_tool_tries_the_link_while_the_script_waits(self):
        script = (RUSTC / "test/links/build.rs").read_text()
        links = (RUSTC / "drive/links.rs").read_text()
        self.assertLess(script.index('at("ready")'), script.index('at("done").exists()'))
        self.assertLess(links.index('tried(&out.join("l"), nonos)'), links.index('out.join("done")'))
        # The tool gives up first, so a step that never met reports here.
        wait = lambda text: int(text.split("const WAIT_MS: u64 = ")[1].split(";")[0].replace("_", ""))
        self.assertLess(wait(links), wait(script))
        self.assertIn('dir.join(&cfg.target).join("release/build")', links)
        self.assertIn('cargo_lib::build(cfg, work, Path::new("work/links"), "links")', links)

    def test_the_refusals_hold_on_the_user_target_alone(self):
        links = (RUSTC / "drive/links.rs").read_text()
        self.assertIn("let nonos = cfg.target == config::TARGET;", links)
        self.assertIn('    if nonos {\n        refused("../../..", "out/up")?;\n        refused("/etc", "out/etc")?;', links)
        self.assertIn('let want: &[u8] = if nonos { b"EACCES\\n" } else { b"x\\n" };', links)
        self.assertIn("e.raw_os_error() == Some(EACCES)", (RUSTC / "test/links/src/main.rs").read_text())

    def test_the_records_and_the_second_start(self):
        expected = (RUSTC / "test/rustc-test.expected").read_text()
        self.assertTrue(expected.endswith("RUN 9 run.links\nPASS run.links\nSUMMARY total 10 pass 10 fail 0 crash 0 timeout 0 skip 0\n"))
        steps = (RUSTC / "test/rustc-test.steps").read_text().splitlines()
        self.assertEqual(steps[-3:], ["type:rustc-test 9", "key:ret", "after:SUMMARY total:1800"])


if __name__ == "__main__":
    unittest.main()
