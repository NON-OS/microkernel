// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! The fixture of `userland/nonos_tokio/check.sh`: one test for each way a
//! test of tokio-test ends, run by the same runner (run/mod.rs).

#![feature(test, custom_test_frameworks)]
#![test_runner(run::all)]

extern crate test;

#[path = "fixture/cases.rs"]
mod cases;
mod run;
