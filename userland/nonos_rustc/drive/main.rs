// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! rustc-test: rustc of this build in this program, as a library
//! (rustc_driver), and the steps that build hello world and ripgrep with it.
//! One run (runner.rs): the run directory made by one exclusive create, the
//! carried files written under <run>/tool, each step of steps.rs in order,
//! one record each (RUN, then PASS or FAIL with its reason) and a SUMMARY
//! line in the form tools/nonos_libc_compare reads, then the run removed.
//!
//!   rustc-test            every step
//!   rustc-test N          from step N, in a fresh run
//!   rustc-test RUSTC ...  rustc itself, in this process: the form cargo
//!                         starts it in, as its RUSTC_WRAPPER, with RUSTC
//!                         `rustc` or SYSROOT/bin/rustc (wrapper.rs)

#![feature(rustc_private)]

#[cfg(link_in_process)]
extern crate rustc_codegen_ssa;
extern crate rustc_driver;

mod compile;
mod config;
mod confine;
mod counts;
mod elf;
#[cfg(link_in_process)]
mod link;
#[cfg(link_in_process)]
mod link_args;
mod mode;
mod pack;
mod run;
mod runner;
mod steps;
mod vendor;
mod wrapper;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1) {
        Some(prog) if confine::env::is_wrapper(prog) => wrapper::run(&args[1..]),
        _ => runner::main(&args),
    }
}
