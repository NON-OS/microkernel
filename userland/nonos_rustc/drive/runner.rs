// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The run: one exclusive create of the run directory, the carried files
//! written out under <run>/tool, the steps from the one asked for, a record
//! each and the SUMMARY line, in the words of cc-test
//! (userland/nonos_llvm/cc/runner.c), so one comparison reads both, then
//! the run directory removed whole. The run is RUSTC_TEST_WORK on the build
//! machine, else the working directory, which on NONOS is the root the
//! kernel gave this start. A run directory already there is never used.

use std::io::Write;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::config::Config;
use crate::counts::Counts;
use crate::{pack, steps};

fn say(line: &str) {
    let mut out = std::io::stdout().lock();
    // A record that cannot be written has nowhere else to go.
    let _ = writeln!(out, "{line}").and_then(|()| out.flush());
}

/// The first step to run, or the exit code of a usage error.
fn start(args: &[String], n: usize) -> Result<usize, ExitCode> {
    let from = match args {
        [] | [_] => Some(0),
        [_, word] => word.parse::<usize>().ok().filter(|&from| from < n),
        _ => None,
    };
    from.ok_or_else(|| {
        say(&format!("usage: rustc-test [N], N below {n}"));
        ExitCode::from(2)
    })
}

/// The run directory, made by one mkdir of mode 0700 with no parents.
fn make_run() -> Result<PathBuf, String> {
    let run = match std::env::var_os("RUSTC_TEST_WORK") {
        Some(work) => std::path::absolute(work),
        None => std::env::current_dir(),
    }
    .map_err(|e| e.to_string())?;
    std::fs::DirBuilder::new().mode(0o700).create(&run).map_err(|e| e.to_string())?;
    Ok(run)
}

/// The run removed whole; `code` when it went, else 2 with the reason.
fn end_run(run: &Path, code: ExitCode) -> ExitCode {
    match std::fs::remove_dir_all(run) {
        Ok(()) => code,
        Err(e) => {
            say(&format!("rustc-test: the run directory was not removed: {e}"));
            ExitCode::from(2)
        }
    }
}

pub fn main(args: &[String]) -> ExitCode {
    let n = steps::count();
    let from = match start(args, n) {
        Ok(from) => from,
        Err(code) => return code,
    };
    let run = match make_run() {
        Ok(run) => run,
        Err(why) => {
            say(&format!("rustc-test: the run directory was not made: {why}"));
            return ExitCode::from(2);
        }
    };
    let work = run.join("tool");
    let ready = std::fs::create_dir(&work)
        .map_err(|e| e.to_string())
        .and_then(|()| pack::unpack(&work))
        .and_then(|_| std::env::set_current_dir(&work).map_err(|e| e.to_string()))
        .and_then(|()| std::fs::create_dir("out").map_err(|e| e.to_string()));
    if let Err(why) = ready {
        say(&format!("rustc-test: the carried files were not written: {why}"));
        return end_run(&run, ExitCode::from(2));
    }
    let cfg = match Config::with_toolchain(Some(&work)) {
        Ok(cfg) => cfg,
        Err(why) => {
            say(&format!("rustc-test: {why}"));
            return end_run(&run, ExitCode::from(2));
        }
    };
    let mut c = Counts::default();
    for i in from..n {
        say(&format!("RUN {i} {}", steps::name(i)));
        match steps::run(i, &cfg, &work) {
            Ok(detail) => {
                c.pass += 1;
                let sep = if detail.is_empty() { "" } else { ": " };
                say(&format!("PASS {}{sep}{detail}", steps::name(i)));
            }
            Err(why) => {
                c.fail += 1;
                say(&format!("FAIL {}: {why}", steps::name(i)));
            }
        }
    }
    say(&format!(
        "SUMMARY total {} pass {} fail {} crash 0 timeout 0 skip 0",
        c.total(),
        c.pass,
        c.fail
    ));
    let code = if c.fail == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE };
    end_run(&run, code)
}
