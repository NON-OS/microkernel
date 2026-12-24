// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! rustc-test: rustc and cargo of this build in this program, as libraries
//! (rustc_driver, cargo), and the steps that build hello world and ripgrep
//! with them. One run (runner.rs): the run directory made by one exclusive
//! create, the carried files written under <run>/tool, each step of
//! steps.rs in order, one record each (RUN, then PASS or FAIL with its
//! reason) and a SUMMARY line in the form tools/nonos_libc_compare reads,
//! then the run removed.
//!
//!   rustc-test            every step
//!   rustc-test N          from step N, in a fresh run
//!   rustc-test --version  what `rustc --version` prints (compile.rs)

#![feature(rustc_private)]

#[cfg(link_in_process)]
extern crate rustc_codegen_ssa;
extern crate rustc_driver;

extern crate cargo;
extern crate cargo_util;

mod cargo_exec;
mod cargo_lib;
mod cargo_rustc;
mod cargo_target;
mod compile;
mod config;
mod confine;
mod counts;
mod elf;
#[cfg(link_in_process)]
mod link;
#[cfg(link_in_process)]
mod link_args;
mod links;
mod pack;
mod program;
mod run;
mod runner;
mod slot;
mod steps;
mod streams;
mod tree;
mod unit_copy;
mod unit_fresh;
mod unit_plan;
mod unit_root;
mod unit_rule;
mod unit_walk;
mod unpack;
mod vendor;

use std::process::ExitCode;

fn main() -> ExitCode {
    if streams::standard_open().is_err() {
        return ExitCode::from(2);
    }
    let args: Vec<String> = std::env::args().collect();
    match args.as_slice() {
        [_, flag] if flag == "--version" => match compile::version() {
            0 => ExitCode::SUCCESS,
            _ => ExitCode::FAILURE,
        },
        // cargo names this program as RUSTC and CARGO, so a build script
        // that starts it for anything else runs no step of its own.
        _ if std::env::var_os("CARGO_PKG_NAME").is_some() => {
            eprintln!("rustc-test: started by a build script: refused (EPERM)");
            ExitCode::from(2)
        }
        _ => runner::main(&args),
    }
}
