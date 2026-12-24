// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The steps of rustc-test, run in the work directory: hello world compiled
//! by rustc in this process, linked, checked as the loader takes it and run;
//! then ripgrep, from its sources and the vendored crates its Cargo.lock
//! pins, built by cargo in this process offline (cargo_lib.rs), checked and
//! run on the fixture; then the links of a rooted tool (links.rs). A
//! program built here runs as step k in
//! <run>/child/<k>, beside the work directory <run>/tool, with the files the
//! step names copied in (run::in_child); its image is read from the tool.
//! Each step is Ok with an optional detail, or Err with the reason it
//! failed.

use std::path::Path;
use std::process::Command;

use crate::config::Config;
use crate::{cargo_lib, cargo_target, compile, elf, links, run, vendor};

/// A step, given the work directory and the child directory of its index.
type Step = fn(&Config, &Path, &Path) -> Result<String, String>;

const STEPS: [(&str, Step); 10] = [
    ("hello.compile", |cfg, _, _| hello_compile(cfg)),
    ("hello.link", |cfg, _, _| hello_link(cfg)),
    ("hello.elf", |_, _, _| elf::static_pie("out/hello")),
    ("hello.run", |_, work, child| {
        let mut cmd = Command::new(work.join("out/hello"));
        run::expect(run::in_child(&mut cmd, child, &[])?, "work/hello.expected")
    }),
    ("rg.vendor", |_, _, _| vendor::check(Path::new("work/rg"))),
    ("rg.build", |cfg, work, _| rg_build(cfg, work)),
    ("rg.elf", |cfg, work, _| elf::static_pie(&rg(cfg, work)?)),
    ("rg.search", |cfg, work, child| {
        rg_run(cfg, work, child, &["-n", "-i", "nonos", "work/fixture"], "work/search.expected")
    }),
    ("rg.count", |cfg, work, child| {
        rg_run(cfg, work, child, &["-c", "r[a-z]+c", "work/fixture"], "work/count.expected")
    }),
    ("run.links", links::step),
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

/// Where cargo puts the ripgrep it builds for the target: below the
/// target directory of the build `rg` in the run (cargo_target.rs).
fn rg(cfg: &Config, work: &Path) -> Result<String, String> {
    let dir = cargo_target::place(work, "rg")?.dir;
    Ok(format!("{}/{}/release/rg", dir.display(), cfg.target))
}

/// The most lines of cargo.log a failed build records, and the most
/// characters of each: enough for a diagnostic of rustc and the lines of
/// the linker under it, and a bound on the one line of the record.
const LOG_LINES: usize = 32;
const LOG_WIDTH: usize = 160;

fn rg_build(cfg: &Config, work: &Path) -> Result<String, String> {
    if let Err(why) = cargo_lib::build(cfg, work, Path::new("work/rg"), "rg") {
        let log = std::fs::read(work.join(cargo_lib::LOG)).unwrap_or_default();
        return Err(format!("{why} | {}", run::last(&log, LOG_LINES, LOG_WIDTH)));
    }
    let rg = rg(cfg, work)?;
    if Path::new(&rg).is_file() {
        Ok(String::new())
    } else {
        Err(format!("cargo made no {rg}"))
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
    let mut cmd = Command::new(rg(cfg, work)?);
    cmd.args(["--sort", "path", "--color", "never"]).args(args);
    run::expect(run::in_child(&mut cmd, child, &["work/fixture"])?, expected)
}
