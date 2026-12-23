// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! cargo in this process, as a library (ADR 0006, cargo page): ripgrep
//! built offline and locked through `compile_with_exec`, one job at a time,
//! its compile commands and its probes run by rustc here (cargo_exec.rs,
//! cargo_rustc.rs).
//! cargo starts only the build scripts, which inherit the variables of this
//! process. Its configuration reads none of them but those set here; it
//! reads no configuration above the crate, keeps its home under out/ and
//! writes what it prints to out/cargo.log.

use std::collections::HashMap;
use std::fs::File;
use std::path::Path;
use std::sync::Arc;

use cargo::core::compiler::{BuildConfig, Executor, UserIntent};
use cargo::core::{Shell, Verbosity, Workspace};
use cargo::ops::{compile_with_exec, CompileOptions};
use cargo::util::context::JobsConfig;
use cargo::util::interning::InternedString;
use cargo::{CargoResult, GlobalContext};

use crate::cargo_exec::{self, InProcess};
use crate::cargo_rustc::{self, Rustc};
use crate::config::Config;
use crate::confine;
use crate::program;

/// Variables of the process that cargo-util or the rustc here read, beyond
/// those confine_env.rs refuses: the search stop, where an ICE report is
/// written, the version the build scripts read, and the log of rustc.
const STEERING: &[&str] =
    &["__CARGO_TEST_ROOT", "RUSTC_ICE", "RUSTC_OVERRIDE_VERSION_STRING", "RUSTC_LOG"];

/// What cargo prints, under `work`.
pub const LOG: &str = "out/cargo.log";

fn absolute(p: &Path) -> Result<std::path::PathBuf, String> {
    std::path::absolute(p).map_err(|e| format!("{}: {e}", p.display()))
}

/// The crate at `krate` built for the target of `cfg` in the release
/// profile, into `target_dir`; `work` holds what cargo keeps. Once per run
/// of this program: the hooks are set once.
pub fn build(cfg: &Config, work: &Path, krate: &Path, target_dir: &Path) -> Result<(), String> {
    // rustc and rust-lld run here and read the variables of this process.
    let names: Vec<String> =
        std::env::vars_os().filter_map(|(n, _)| n.into_string().ok()).collect();
    confine::env::check(&names)?;
    if let Some(n) = names.iter().find(|n| STEERING.contains(&n.as_str())) {
        return Err(format!("{n}: a variable that steers cargo or rustc here (EPERM)"));
    }
    let (krate, target_dir) = (absolute(krate)?, absolute(target_dir)?);
    let (home, calls) =
        (absolute(&work.join("out/cargo-home"))?, absolute(&work.join("out/calls"))?);
    for dir in [&home, &calls] {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    // The RUSTC each command names and a build script is given: this
    // program, where rustc runs. A script that starts it to probe rustc,
    // as anyhow and serde do, is refused, EPERM on NONOS and the usage of
    // the runner on Linux, so both build with the same cfgs.
    let program = program::this(std::env::current_exe(), std::env::args().next().as_deref())?;
    let rustc = Rustc { cfg: cfg.clone(), program: program.clone(), calls };
    cargo_rustc::RUSTC.set(rustc).map_err(|_| "cargo already ran in this process".to_string())?;
    cargo::util::rustc::PROBE
        .set(cargo_exec::probe)
        .map_err(|_| "the probe of cargo is already set".to_string())?;
    // A hook of the jobserver turns the start of a build script from
    // posix_spawn to fork, which NONOS lacks (patch 0009).
    cargo::core::compiler::SPAWN_WITHOUT_FORK
        .set(())
        .map_err(|()| "the spawn flag of cargo is already set".to_string())?;
    let log = work.join(LOG);
    let log = File::create(&log).map_err(|e| format!("{}: {e}", log.display()))?;
    let vars = [
        ("RUSTC", program.display().to_string()),
        ("CARGO", program.display().to_string()),
        ("CARGO_HOME", home.display().to_string()),
        ("CARGO_ENCODED_RUSTFLAGS", cfg.encoded_rustflags()),
    ];
    let env: HashMap<String, String> = vars.into_iter().map(|(n, v)| (n.to_string(), v)).collect();
    compile(cfg, Shell::from_write(Box::new(log)), &krate, home, target_dir, env)
        .map_err(|e| format!("{e:#}").replace('\n', " | "))
}

fn compile(
    cfg: &Config,
    mut shell: Shell,
    krate: &Path,
    home: std::path::PathBuf,
    target_dir: std::path::PathBuf,
    env: HashMap<String, String>,
) -> CargoResult<()> {
    shell.set_verbosity(Verbosity::Normal);
    let mut gctx = GlobalContext::new(shell, krate.to_path_buf(), home);
    gctx.set_env(env);
    gctx.set_search_stop_path(krate);
    gctx.configure(0, false, Some("never"), false, true, true, &Some(target_dir), &[], &[])?;
    if gctx.jobserver_from_env().is_some() {
        return cargo_rustc::refused("a jobserver of the process: one job at a time (EPERM)");
    }
    // build-std prints the target spec in a child of cargo, not a probe.
    if gctx.cli_unstable().build_std.is_some() {
        return cargo_rustc::refused("build-std: cargo would start rustc (EPERM)");
    }
    let ws = Workspace::new(&krate.join("Cargo.toml"), &gctx)?;
    let mut opts = CompileOptions::new(&gctx, UserIntent::Build)?;
    let targets = [cfg.target.clone()];
    let jobs = Some(JobsConfig::Integer(1));
    opts.build_config = BuildConfig::new(&gctx, jobs, false, &targets, UserIntent::Build)?;
    opts.build_config.requested_profile = InternedString::new("release");
    let exec: Arc<dyn Executor> = Arc::new(InProcess);
    compile_with_exec(&ws, &opts, &exec).map(drop)
}
