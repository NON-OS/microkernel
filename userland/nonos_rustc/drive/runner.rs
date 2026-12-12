// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The run: the carried files written out, the steps from the one asked
//! for, a record each and the SUMMARY line, in the words of cc-test
//! (userland/nonos_llvm/cc/runner.c), so one comparison reads both.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use crate::config::Config;
use crate::place::{self, Counts};
use crate::{pack, steps};

const WORK: &str = "/tmp/rustc";

fn say(line: &str) {
    let mut out = std::io::stdout().lock();
    // A record that cannot be written has nowhere else to go.
    let _ = writeln!(out, "{line}").and_then(|()| out.flush());
}

/// The first step to run, the counts it starts from, or the exit code of
/// a run that has nothing to do.
fn start(args: &[String], n: usize) -> Result<(usize, Counts), ExitCode> {
    match args.get(1).map(String::as_str) {
        None => Ok((0, Counts::default())),
        Some("resume") => match place::read(n) {
            None => Ok((0, Counts::default())),
            Some((at, _)) if at == n => {
                say("SUMMARY already complete in this boot");
                Err(ExitCode::SUCCESS)
            }
            Some((at, mut c)) => {
                say(&format!("CRASH {} (it ended the process or was stopped)", steps::name(at)));
                c.crash += 1;
                Ok((at + 1, c))
            }
        },
        Some(word) => match word.parse::<usize>() {
            Ok(from) if from < n => Ok((from, Counts::default())),
            _ => {
                say(&format!("usage: rustc-test [N | resume], N below {n}"));
                Err(ExitCode::from(2))
            }
        },
    }
}

pub fn main(args: &[String]) -> ExitCode {
    let work =
        std::env::var_os("RUSTC_TEST_WORK").map_or_else(|| PathBuf::from(WORK), PathBuf::from);
    let ready = std::fs::create_dir_all(&work)
        .map_err(|e| e.to_string())
        .and_then(|()| pack::unpack(&work))
        .and_then(|_| std::env::set_current_dir(&work).map_err(|e| e.to_string()))
        .and_then(|()| std::fs::create_dir_all("out").map_err(|e| e.to_string()));
    if let Err(why) = ready {
        say(&format!("rustc-test: the carried files were not written: {why}"));
        return ExitCode::from(2);
    }
    let cfg = match Config::with_toolchain(Some(&work)) {
        Ok(cfg) => cfg,
        Err(why) => {
            say(&format!("rustc-test: {why}"));
            return ExitCode::from(2);
        }
    };
    let n = steps::count();
    let (from, mut c) = match start(args, n) {
        Ok(s) => s,
        Err(code) => return code,
    };
    for i in from..n {
        if let Err(why) = place::write(i, &c) {
            say(&why);
        }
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
    if let Err(why) = place::write(n, &c) {
        say(&why);
    }
    say(&format!(
        "SUMMARY total {} pass {} fail {} crash {} timeout 0 skip 0",
        c.total(),
        c.pass,
        c.fail,
        c.crash
    ));
    if c.fail == 0 && c.crash == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
