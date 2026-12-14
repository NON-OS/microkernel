// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The steps of rustc-test, run in the work directory: hello world compiled
//! by rustc in this process, linked, checked as the loader takes it and run;
//! then ripgrep, from its sources and the vendored crates its Cargo.lock
//! pins, built by cargo offline with this program as its rustc, checked and
//! run on the fixture. A program built here runs as step k in
//! <run>/child/<k>, beside the work directory <run>/tool, with the files the
//! step names copied in (run::in_child); its image is read from the tool.
//! Each step is Ok with an optional detail, or Err with the reason it
//! failed.

use std::path::Path;
use std::process::Command;

use crate::config::Config;
use crate::{compile, elf, run, vendor};

/// A step, given the work directory and the child directory of its index.
type Step = fn(&Config, &Path, &Path) -> Result<String, String>;

const STEPS: [(&str, Step); 9] = [
    ("hello.compile", |cfg, _, _| hello_compile(cfg)),
    ("hello.link", |cfg, _, _| hello_link(cfg)),
    ("hello.elf", |_, _, _| elf::static_pie("out/hello")),
    ("hello.run", |_, work, child| {
        let mut cmd = Command::new(work.join("out/hello"));
        run::expect(run::in_child(&mut cmd, child, &[])?, "work/hello.expected")
    }),
    ("rg.vendor", |_, _, _| vendor::check(Path::new("work/rg"))),
    ("rg.build", |cfg, work, _| rg_build(cfg, work)),
    ("rg.elf", |cfg, _, _| elf::static_pie(&rg(cfg))),
    ("rg.search", |cfg, work, child| {
        rg_run(cfg, work, child, &["-n", "-i", "nonos", "work/fixture"], "work/search.expected")
    }),
    ("rg.count", |cfg, work, child| {
        rg_run(cfg, work, child, &["-c", "r[a-z]+c", "work/fixture"], "work/count.expected")
    }),
];

pub fn count() -> usize {
    STEPS.len()
}

pub fn name(i: usize) -> &'static str {
    STEPS.get(i).map_or("?", |s| s.0)
}

/// Step `i` in the work directory `work`, <run>/tool; its child directory
/// is <run>/child/<i>.
pub fn run(i: usize, cfg: &Config, work: &Path) -> Result<String, String> {
    let child = work.parent().map(|run| run.join("child").join(i.to_string()));
    match (STEPS.get(i), child) {
        (Some((_, step)), Some(child)) => step(cfg, work, &child),
        (None, _) => Err(format!("no step {i}")),
        (_, None) => Err(format!("no run directory above {}", work.display())),
    }
}

fn hello_compile(cfg: &Config) -> Result<String, String> {
    let t = cfg.target.as_str();
    let args =
        ["--edition=2024", "--target", t, "-Copt-level=2", "--emit=obj", "-o", "out/hello.o"];
    compile::step(cfg, &[&args[..], &["work/hello.rs"]].concat(), "out/hello.o")?;
    elf::relocatable("out/hello.o")
}

fn hello_link(cfg: &Config) -> Result<String, String> {
    let t = cfg.target.as_str();
    let args =
        ["--edition=2024", "--target", t, "-Copt-level=2", "-o", "out/hello", "work/hello.rs"];
    compile::step(cfg, &args, "out/hello")
}

/// Where cargo puts the ripgrep it builds for the target.
fn rg(cfg: &Config) -> String {
    format!("out/rg/{}/release/rg", cfg.target)
}

fn rg_build(cfg: &Config, work: &Path) -> Result<String, String> {
    let me = std::env::current_exe().map_err(|e| format!("this program is not found: {e}"))?;
    // The wrapper takes its sysroot from RUSTC alone, which cargo hands it
    // as argv[1] and a build script cannot set (confine_env.rs).
    let rustc = match &cfg.sysroot {
        Some(root) => std::path::absolute(root.join("bin/rustc")).map_err(|e| e.to_string())?,
        None => "rustc".into(),
    };
    let mut cmd = Command::new(&cfg.cargo);
    cmd.args(["build", "--offline", "--locked", "--release", "--target", &cfg.target])
        .current_dir("work/rg")
        .env("RUSTC", rustc)
        .env("RUSTC_WRAPPER", me)
        .env("CARGO_TARGET_DIR", work.join("out/rg"))
        .env("CARGO_ENCODED_RUSTFLAGS", cfg.encoded_rustflags())
        .env("CARGO_BUILD_JOBS", "2")
        .env("CARGO_TERM_COLOR", "never");
    run::status(&mut cmd)?;
    if Path::new(&rg(cfg)).is_file() {
        Ok(String::new())
    } else {
        Err(format!("cargo made no {}", rg(cfg)))
    }
}

/// ripgrep run in `child` on the fixture copied there.
fn rg_run(
    cfg: &Config,
    work: &Path,
    child: &Path,
    args: &[&str],
    expected: &str,
) -> Result<String, String> {
    let mut cmd = Command::new(work.join(rg(cfg)));
    cmd.args(["--sort", "path", "--color", "never"]).args(args);
    run::expect(run::in_child(&mut cmd, child, &["work/fixture"])?, expected)
}
