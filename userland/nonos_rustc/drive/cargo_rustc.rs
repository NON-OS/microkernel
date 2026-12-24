// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A command cargo hands rustc-test, run as rustc in this process (ADR
//! 0006, cargo page) for the `Executor` and the probe hook of
//! cargo_exec.rs. Before rustc runs, a command must name the RUSTC cargo
//! was given; the variables cargo sets go to rustc as `--env-set`
//! (confine_env.rs); a command with no `--target`, a build script, takes
//! the host flags; the command is checked (confine.rs); and no feature
//! gate is left open. rustc runs in the directory cargo set, with its
//! streams on files (streams.rs).

use std::io;
use std::path::PathBuf;
use std::sync::Mutex;

use cargo::CargoResult;
use cargo_util::ProcessBuilder;

use crate::cargo_target::Target;
use crate::config::{runtime_object, Config};
use crate::slot::Slot;
use crate::{compile, confine, streams};

/// What the rustc of cargo runs with: the configuration, the RUSTC cargo
/// was given, the absolute directory the calls write their streams in, and
/// the run and target directory of the build (cargo_target.rs).
pub struct Rustc {
    pub cfg: Config,
    pub program: PathBuf,
    pub calls: PathBuf,
    pub target: Target,
}

/// Held by each build while cargo runs (slot.rs): the probe hook and the
/// root hook of a build script (unit_root.rs) are plain `fn`s.
pub static RUSTC: Slot<Rustc> = Slot::new();

pub fn refused<T>(why: &str) -> CargoResult<T> {
    let e = io::Error::new(io::ErrorKind::PermissionDenied, format!("rustc-test: refused {why}"));
    Err(e.into())
}

pub fn utf8(s: &std::ffi::OsStr) -> CargoResult<String> {
    match s.to_str() {
        Some(s) => Ok(s.to_string()),
        None => refused(&format!("{}: not UTF-8 (EINVAL)", s.display())),
    }
}

/// The argv of rustc for `cmd`, held as the module says.
fn line(rustc: &Rustc, cmd: &ProcessBuilder) -> CargoResult<Vec<String>> {
    if cmd.get_program() != rustc.program.as_os_str() {
        return refused(&format!(
            "{}: not the rustc of this build (EPERM)",
            cmd.get_program().display()
        ));
    }
    let mut args = cmd.get_args().map(|a| utf8(a)).collect::<CargoResult<Vec<String>>>()?;
    let mut vars = Vec::new();
    for (name, value) in cmd.get_envs() {
        vars.push((name.clone(), value.as_deref().map(utf8).transpose()?));
    }
    let mut line = confine::env::env_set(&vars).or_else(|why| refused(&why))?;
    let cfg = &rustc.cfg;
    if !args.iter().any(|a| a == "--target" || a.starts_with("--target=")) && args.len() > 1 {
        line.extend(cfg.host_flags.iter().cloned());
    }
    // The arguments of rustc-test go first, so no last argument of cargo
    // that takes a value can take one of them.
    line.append(&mut args);
    let own = cfg.sysroot.as_deref().map(runtime_object);
    let deps = confine::deps_dirs(&line);
    confine::check(&line, own.as_deref(), &cfg.host_flags, &deps).or_else(|why| refused(&why))?;
    let mut argv = vec!["rustc".to_string(), confine::NO_FEATURES.to_string()];
    argv.extend(line);
    Ok(argv)
}

/// Held across a call: the streams and the directory are of the process.
static ONE_CALL: Mutex<()> = Mutex::new(());

/// rustc for `cmd` in this process, in the directory `cmd` names: its
/// exit code and what it wrote.
pub fn run(rustc: &Rustc, cmd: &ProcessBuilder) -> CargoResult<(i32, streams::Written)> {
    let argv = line(rustc, cmd)?;
    let _one = ONE_CALL.lock().or_else(|_| refused("a call after one that panicked"))?;
    let back = std::env::current_dir()?;
    if let Some(dir) = cmd.get_cwd() {
        std::env::set_current_dir(dir)?;
    }
    let ran = streams::captured(&rustc.calls, || compile::rustc(&rustc.cfg, &argv));
    let returned = std::env::set_current_dir(&back);
    let ran = ran?;
    returned?;
    Ok(ran)
}
