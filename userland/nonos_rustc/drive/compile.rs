// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! rustc in this process: rustc_driver::run_compiler, as the rustc program
//! runs it, with its fatal errors and its panics turned into an exit code.
//! A compile runs here and starts no child. A link step runs ld.lld here
//! too when rustc-test is built for NONOS (`--cfg link_in_process`, link.rs);
//! the Linux reference starts rust-lld, as rustc does there.

use crate::config::Config;

struct Plain;

/// The exit code of rustc when the compiler panics.
const ICE: i32 = 101;

impl rustc_driver::Callbacks for Plain {}

/// rustc with `args` (the first is the name of the program, as in argv),
/// given the sysroot of the configuration, as a command naming one is
/// refused (confine.rs). Returns the exit code of the compiler.
pub fn rustc(cfg: &Config, args: &[String]) -> i32 {
    // Second, after the program: a last argument of cargo that takes a
    // value cannot take this one.
    let mut argv: Vec<String> = args.to_vec();
    if let Some(root) = &cfg.sysroot {
        argv.insert(1.min(argv.len()), format!("--sysroot={}", root.display()));
    }
    if let Some(flag) = crate::config::spec_flag(&argv) {
        argv.insert(1.min(argv.len()), flag.to_string());
    }
    #[cfg(link_in_process)]
    crate::link::install();
    driver(&argv)
}

/// `rustc --version`, by rustc in this process: the one question a build
/// script may ask of the RUSTC cargo gives it, this program (cargo.md).
pub fn version() -> i32 {
    driver(&["rustc".to_string(), "--version".to_string()])
}

fn driver(argv: &[String]) -> i32 {
    // catch_with_exit_code resumes any panic but a fatal error, so an ICE
    // would unwind through the caller, which may have the streams of this
    // process on files (streams.rs).
    let run =
        || rustc_driver::catch_with_exit_code(|| rustc_driver::run_compiler(argv, &mut Plain));
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).unwrap_or(ICE)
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
