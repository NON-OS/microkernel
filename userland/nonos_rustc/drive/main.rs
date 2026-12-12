// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! rustc-test: rustc of this build in this program, as a library
//! (rustc_driver), and the steps that build hello world and ripgrep with it.
//! The carried files are written under the work directory (/tmp/rustc, or
//! RUSTC_TEST_WORK), then each step of steps.rs runs in order, one record
//! each (RUN, then PASS or FAIL with its reason) and a SUMMARY line in the
//! form tools/nonos_libc_compare reads.
//!
//!   rustc-test            every step
//!   rustc-test N          from step N
//!   rustc-test resume     after a step that ended the process: that step
//!                         is a CRASH and the run goes on from the next one
//!   rustc-test RUSTC ...  rustc itself, in this process: the form cargo
//!                         starts it in, as its RUSTC_WRAPPER, with RUSTC
//!                         `rustc` or SYSROOT/bin/rustc (wrapper.rs)

#![feature(rustc_private)]

extern crate rustc_driver;

mod compile;
mod config;
mod confine;
mod elf;
mod mode;
mod pack;
mod place;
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
