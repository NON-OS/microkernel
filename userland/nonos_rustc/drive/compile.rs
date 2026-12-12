// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! rustc in this process: rustc_driver::run_compiler, as the rustc program
//! runs it, with the fatal errors of the compiler turned into an exit code.
//! A compile runs here and starts no child; only a link step starts the
//! linker the target names (rust-lld), as rustc does on every host.

use std::process::ExitCode;

use crate::config::Config;

struct Plain;

impl rustc_driver::Callbacks for Plain {}

/// rustc with `args` (the first is the name of the program, as in argv),
/// given the sysroot of the configuration unless `args` names one. Returns
/// the exit code of the compiler.
pub fn rustc(cfg: &Config, args: &[String]) -> i32 {
    let mut argv: Vec<String> = args.to_vec();
    if let Some(root) = &cfg.sysroot {
        if !argv.iter().any(|a| a == "--sysroot" || a.starts_with("--sysroot=")) {
            argv.push(format!("--sysroot={}", root.display()));
        }
    }
    rustc_driver::catch_with_exit_code(|| rustc_driver::run_compiler(&argv, &mut Plain))
}

/// `rustc-test rustc ARGS...`: cargo starts this program as its
/// RUSTC_WRAPPER with RUSTC=rustc, so `args` is `rustc` and what cargo
/// asks of it, `-vV` included.
pub fn as_wrapper(args: &[String]) -> ExitCode {
    let cfg = match Config::from_env() {
        Ok(cfg) => cfg,
        Err(why) => {
            eprintln!("rustc-test: {why}");
            return ExitCode::from(2);
        }
    };
    let mut argv = args.to_vec();
    // A command without --target builds for the triple rustc runs as: a
    // build script, which cargo then starts.
    if !args.iter().any(|a| a == "--target" || a.starts_with("--target=")) && args.len() > 2 {
        argv.extend(cfg.host_flags.iter().cloned());
    }
    match rustc(&cfg, &argv) {
        0 => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}

/// One rustc command of a step: Ok when the compiler exits 0 and `made`
/// is a file afterwards.
pub fn step(cfg: &Config, args: &[&str], made: &str) -> Result<String, String> {
    let mut argv = vec!["rustc".to_string()];
    argv.extend(args.iter().map(|a| a.to_string()));
    argv.extend(cfg.rustflags.iter().cloned());
    match rustc(cfg, &argv) {
        0 if std::path::Path::new(made).is_file() => Ok(String::new()),
        0 => Err(format!("rustc exited 0 but made no {made}")),
        code => Err(format!("rustc exited {code}")),
    }
}
