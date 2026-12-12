// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! `rustc-test RUSTC ARGS...`: rustc-test as the RUSTC_WRAPPER of cargo
//! (ADR 0006, rustc page, T3), where RUSTC is what the runner set
//! (steps.rs) and ARGS what cargo asks of it, `-vV` included. Before rustc
//! runs in this process: a variable that steers rustc or rust-lld refused
//! and one of the runner or the loader removed (confine_env.rs), the
//! sysroot from RUSTC alone (config.rs), the command checked
//! (confine.rs), and then no feature gate left open (`NO_FEATURES`).

use std::process::ExitCode;

use crate::config::{runtime_object, Config};
use crate::{compile, confine};

fn refused(why: &str) -> ExitCode {
    eprintln!("rustc-test: refused {why}");
    ExitCode::FAILURE
}

pub fn run(args: &[String]) -> ExitCode {
    let mut names = Vec::new();
    for (name, _) in std::env::vars_os() {
        match name.into_string() {
            Ok(n) => names.push(n),
            Err(n) => return refused(&format!("{}: a name not UTF-8 (EINVAL)", n.display())),
        }
    }
    if let Err(why) = confine::env::check(&names) {
        return refused(&why);
    }
    for name in names.iter().filter(|n| confine::env::removed(n)) {
        // SAFETY: this program has started no thread yet: no other thread
        // reads or writes the environment.
        unsafe { std::env::remove_var(name) };
    }
    let cfg = Config::for_wrapper(args.first().map_or("", String::as_str));
    let mut argv = args.to_vec();
    // A command without --target builds for the triple rustc runs as: a
    // build script, which cargo then starts.
    if !args.iter().any(|a| a == "--target" || a.starts_with("--target=")) && args.len() > 2 {
        argv.extend(cfg.host_flags.iter().cloned());
    }
    // On the command as rustc gets it, the flags added here included.
    let own = cfg.sysroot.as_deref().map(runtime_object);
    let line = &argv[argv.len().min(1)..];
    let deps = confine::deps_dirs(line);
    if let Err(why) = confine::check(line, own.as_deref(), &cfg.host_flags, &deps) {
        return refused(&why);
    }
    argv.push(confine::NO_FEATURES.to_string());
    match compile::rustc(&cfg, &argv) {
        0 => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}
