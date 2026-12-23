# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""rustc-test (userland/nonos_rustc/drive/runner.rs) built on the build
machine for test_runner.py and test_runner_ends.py: runner.rs, counts.rs and
tree.rs mounted in a crate with two steps of its own, a pack of one file and a
Config in place of steps.rs, pack.rs and config.rs. A FAKE_ variable asks
for one thing: UNPACK fails the unpack, CONFIG fails the Config, FAIL fails
step two, MOVE moves the run away during step two, LINK links out/link to a
directory outside the run."""

import os
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DRIVE = ROOT / "userland/nonos_rustc/drive"
CRATE = """#[path = "DRIVE/runner.rs"]
mod runner;
#[path = "DRIVE/counts.rs"]
mod counts;
#[path = "DRIVE/tree.rs"]
mod tree;
fn fake(name: &str) -> Option<std::ffi::OsString> { std::env::var_os(format!("FAKE_{name}")) }
mod config {
    pub struct Config;
    impl Config {
        pub fn with_toolchain(_: Option<&std::path::Path>) -> Result<Config, String> {
            if crate::fake("CONFIG").is_some() { return Err("no toolchain".to_string()); }
            Ok(Config)
        }
    }
}
mod pack {
    pub fn unpack(work: &std::path::Path) -> Result<usize, String> {
        if crate::fake("UNPACK").is_some() { return Err("the pack does not read".to_string()); }
        let dir = work.join("work");
        std::fs::create_dir(&dir).and_then(|()| std::fs::write(dir.join("a.txt"), "carried")).map_err(|e| e.to_string())?;
        Ok(1)
    }
}
mod steps {
    use std::os::unix::fs::PermissionsExt;
    pub fn count() -> usize { 2 }
    pub fn name(i: usize) -> &'static str { if i == 0 { "one" } else { "two" } }
    pub fn run(i: usize, _: &crate::config::Config, work: &std::path::Path) -> Result<String, String> {
        if i == 1 && crate::fake("FAIL").is_some() { return Err("asked to fail".to_string()); }
        std::fs::read("work/a.txt").map_err(|e| e.to_string())?;
        let up = work.parent().ok_or("no run")?;
        let mode = std::fs::metadata(up).map_err(|e| e.to_string())?.permissions().mode();
        match (i, crate::fake("MOVE"), crate::fake("LINK")) {
            (1, Some(to), _) => std::fs::rename(up, to).map_err(|e| e.to_string())?,
            (0, _, Some(to)) => std::os::unix::fs::symlink(to, "out/link").map_err(|e| e.to_string())?,
            _ => {}
        }
        Ok(format!("run mode {:o}", mode & 0o777))
    }
}
fn main() -> std::process::ExitCode { runner::main(&std::env::args().collect::<Vec<_>>()) }
"""


class Harness:
    """The runner built once a test class; run_in starts it in `parent`,
    `preload` its LD_PRELOAD, and ends it after 60 seconds."""

    @classmethod
    def setUpClass(cls):
        cls.tmp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.tmp.cleanup)
        out = Path(cls.tmp.name)
        (out / "main.rs").write_text(CRATE.replace("DRIVE", str(DRIVE)))
        cls.exe = out / "rustc-test"
        subprocess.run(["rustc", "--edition", "2024", "-D", "warnings", str(out / "main.rs"), "-o", str(cls.exe)],
                       check=True, capture_output=True)

    def run_in(self, parent, *args, work="run", preload=None, **fake):
        env = {"PATH": os.environ.get("PATH", "")}
        if preload is not None:
            env["LD_PRELOAD"] = str(preload)
        if work is not None:
            env["RUSTC_TEST_WORK"] = work
        env.update({f"FAKE_{k.upper()}": str(v) for k, v in fake.items()})
        ran = subprocess.run([str(self.exe), *args], cwd=parent, env=env, capture_output=True, text=True,
                             timeout=60)
        return ran.returncode, ran.stdout
