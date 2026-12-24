# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""rustc-test (userland/nonos_rustc/drive) with its own steps.rs and run.rs,
built on the build machine for test_steps_child.py: runner.rs, counts.rs and
tree.rs with them, and a pack, a Config, rustc, cargo, its target
directory, the ELF check, the vendor check and run.links of its own. A link and the fake cargo each put, in place of the
program, a shell script that prints where it runs (child/<k>), what that
directory holds and the files below work/ there. FAKE_TAKEN makes
<run>/child/3 before the step that runs there; FAKE_BARE leaves the fixture
out of the pack."""

import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DRIVE = ROOT / "userland/nonos_rustc/drive"
PROGRAM = '#!/bin/sh\nd=$(pwd); echo "${d#"${d%/*/*}/"}"; ls -A; find work -type f 2>/dev/null | sort\n'
CRATE = r"""#[path = "DRIVE/runner.rs"]
mod runner;
#[path = "DRIVE/counts.rs"]
mod counts;
#[path = "DRIVE/tree.rs"]
mod tree;
#[path = "DRIVE/steps.rs"]
mod steps;
#[path = "DRIVE/run.rs"]
mod run;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
fn fake(name: &str) -> bool { std::env::var_os(format!("FAKE_{name}")).is_some() }
fn put(at: &Path, text: &str) -> Result<String, String> {
    std::fs::create_dir_all(at.parent().ok_or("no parent")?).map_err(|e| e.to_string())?;
    std::fs::write(at, text).map_err(|e| e.to_string())?;
    std::fs::set_permissions(at, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    Ok(String::new())
}
mod config {
    pub struct Config { pub target: String }
    impl Config {
        pub fn with_toolchain(_: Option<&std::path::Path>) -> Result<Config, String> {
            Ok(Config { target: "host".into() })
        }
    }
}
mod cargo_lib {
    use std::path::Path;
    pub const LOG: &str = "out/cargo.log";
    pub fn build(_: &crate::config::Config, work: &Path, krate: &Path, name: &str) -> Result<(), String> {
        let program = std::fs::read_to_string(krate.with_extension("program")).map_err(|e| e.to_string())?;
        let to = crate::cargo_target::place(work, name)?.dir;
        crate::put(&to.join("host/release/rg"), &program).map(drop)
    }
}
mod cargo_target {
    pub struct Target { pub dir: std::path::PathBuf }
    pub fn place(work: &std::path::Path, name: &str) -> Result<Target, String> {
        Ok(Target { dir: work.parent().ok_or("no run")?.join("child/cargo").join(name) })
    }
}
mod compile {
    pub fn step(_: &crate::config::Config, args: &[&str], made: &str) -> Result<String, String> {
        if crate::fake("TAKEN") && made == "out/hello" {
            std::fs::create_dir_all("../child/3").map_err(|e| e.to_string())?;
        }
        crate::put(std::path::Path::new(made), if args.contains(&"--emit=obj") { "" } else { crate::PROGRAM })
    }
}
mod elf {
    pub fn relocatable(_: &str) -> Result<String, String> { Ok(String::new()) }
    pub fn static_pie(_: &str) -> Result<String, String> { Ok(String::new()) }
}
mod vendor {
    pub fn check(_: &std::path::Path) -> Result<String, String> { Ok(String::new()) }
}
mod links {
    use std::path::Path;
    pub fn step(_: &crate::config::Config, _: &Path, _: &Path) -> Result<String, String> { Ok(String::new()) }
}
mod pack {
    pub fn unpack(work: &std::path::Path) -> Result<usize, String> {
        let mut files = vec![("work/rg.program", crate::PROGRAM), ("work/rg/Cargo.toml", ""),
            ("work/hello.expected", "child/3\nout\n"),
            ("work/search.expected", "child/7\nout\nwork\nwork/fixture/a.txt\nwork/fixture/sub/b.txt\n"),
            ("work/count.expected", "child/8\nout\nwork\nwork/fixture/a.txt\nwork/fixture/sub/b.txt\n")];
        if !crate::fake("BARE") { files.extend([("work/fixture/a.txt", "a"), ("work/fixture/sub/b.txt", "b")]); }
        for (name, text) in &files {
            crate::put(&work.join(name), text)?;
        }
        Ok(files.len())
    }
}
const PROGRAM: &str = "PROGRAM_TEXT";
fn main() -> std::process::ExitCode { runner::main(&std::env::args().collect::<Vec<_>>()) }
"""


def rust_str(text):
    return text.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n")


def build(out):
    """The crate built in `out`; the path of the program."""
    text = CRATE.replace("DRIVE", str(DRIVE)).replace("PROGRAM_TEXT", rust_str(PROGRAM))
    (out / "main.rs").write_text(text)
    exe = out / "rustc-test"
    subprocess.run(["rustc", "--edition", "2024", "-D", "warnings", str(out / "main.rs"), "-o", str(exe)],
                   check=True, capture_output=True)
    return exe
