// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! run.links, step L4 of the links of ADR 0006 (links tests): the tool
//! makes out/l naming x and reads through it; a link out of the run,
//! `../../..` or `/etc`, is EPERM. The build script of the fixture crate,
//! a second cargo build of this process, makes OUT_DIR/l in its unit
//! directory and reads it, and the tool gets EACCES while the script lives
//! (it waits for `done`). A link the tool sets down in the root of a child
//! is of the tool: it reads it, and the probe of the crate, run there, gets
//! EACCES. The refusals are rules of NONOS alone; the Linux reference
//! checks only that the same links work. The step makes all it reads, so
//! `rustc-test 9` runs it alone.

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use crate::config::{self, Config};
use crate::{cargo_lib, cargo_target, run};

const EACCES: i32 = 13;
const EPERM: i32 = 1;
/// The wait for the build script, short of its own (test/links/build.rs).
const WAIT_MS: u64 = 120_000;
const POLL_MS: u64 = 50;
/// The lines of cargo.log a failed build records, and their width.
const LOG: (usize, usize) = (8, 160);

fn at(p: &Path, e: io::Error) -> String {
    format!("{}: {e}", p.display())
}

/// A file at `dir`/x holding "x\n" and the link `dir`/l naming x.
fn laid(dir: &Path) -> Result<(), String> {
    let (x, l) = (dir.join("x"), dir.join("l"));
    std::fs::write(&x, "x\n").map_err(|e| at(&x, e))?;
    std::os::unix::fs::symlink("x", &l).map_err(|e| at(&l, e))
}

/// What `l` gives the tool: Ok when it reads as x, or as the rules want.
fn tried(l: &Path, refused: bool) -> Result<(), String> {
    match (std::fs::read(l), refused) {
        (Ok(b), false) if b == b"x\n" => Ok(()),
        (Err(e), true) if e.raw_os_error() == Some(EACCES) => Ok(()),
        (Ok(_), _) => Err(format!("{} read by the tool", l.display())),
        (Err(e), _) => Err(at(l, e)),
    }
}

/// A link naming `name` refused EPERM, never made.
fn refused(name: &str, l: &str) -> Result<(), String> {
    match std::os::unix::fs::symlink(name, l) {
        Ok(()) => Err(format!("a link naming {name} was made")),
        Err(e) if e.raw_os_error() == Some(EPERM) => Ok(()),
        Err(e) => Err(format!("a link naming {name}: {e}, not EPERM")),
    }
}

/// The link of the build script in `build`/links-<hash>/out, tried by the
/// tool once the script left `ready`, then `done` left for it.
fn watch(build: PathBuf, stop: Arc<AtomicBool>, nonos: bool) -> Result<(), String> {
    for _ in 0..WAIT_MS / POLL_MS {
        let units = std::fs::read_dir(&build).into_iter().flatten().flatten();
        for unit in units.filter(|u| u.file_name().to_string_lossy().starts_with("links-")) {
            let out = unit.path().join("out");
            if out.join("ready").exists() {
                let got = tried(&out.join("l"), nonos);
                let done = out.join("done");
                std::fs::write(&done, "").map_err(|e| at(&done, e))?;
                return got;
            }
        }
        if stop.load(Ordering::Acquire) {
            return Err("the build script of links never made its link".into());
        }
        std::thread::sleep(Duration::from_millis(POLL_MS));
    }
    Err("no build script of links within the wait".into())
}

/// The fixture crate built with the watch beside it.
fn build(cfg: &Config, work: &Path, nonos: bool) -> Result<PathBuf, String> {
    let dir = cargo_target::place(work, "links")?.dir;
    let stop = Arc::new(AtomicBool::new(false));
    // The script runs for the target, so its unit lies below the triple.
    let (build, seen) = (dir.join(&cfg.target).join("release/build"), Arc::clone(&stop));
    let watcher = std::thread::spawn(move || watch(build, seen, nonos));
    let built = cargo_lib::build(cfg, work, Path::new("work/links"), "links");
    stop.store(true, Ordering::Release);
    let watched = watcher.join().map_err(|_| "the watch of the build script ended".to_string())?;
    if let Err(why) = built {
        let log = std::fs::read(work.join(cargo_lib::LOG)).unwrap_or_default();
        return Err(format!("{why} | {}", run::last(&log, LOG.0, LOG.1)));
    }
    watched?;
    Ok(dir.join(&cfg.target).join("release/links"))
}

pub fn step(cfg: &Config, work: &Path, child: &Path) -> Result<String, String> {
    // The rules of the links hold on NONOS, where the run builds for its
    // user target; the Linux reference builds for the host and has none.
    let nonos = cfg.target == config::TARGET;
    laid(Path::new("out"))?;
    tried(Path::new("out/l"), false)?;
    if nonos {
        refused("../../..", "out/up")?;
        refused("/etc", "out/etc")?;
    }
    let probe = build(cfg, work, nonos)?;
    let mut cmd = Command::new(probe);
    run::in_child(&mut cmd, child, &[])?.arg("l");
    laid(child)?;
    tried(&child.join("l"), false)?;
    let out = cmd.output().map_err(|e| format!("the probe not started: {e}"))?;
    let want: &[u8] = if nonos { b"EACCES\n" } else { b"x\n" };
    if !out.status.success() || out.stdout != want {
        return Err(format!("the probe in the child read {}", run::tail(&out.stdout)));
    }
    Ok(String::new())
}
