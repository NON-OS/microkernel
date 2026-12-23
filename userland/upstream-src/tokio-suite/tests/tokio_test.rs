// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! tokio-test: the integration tests of the vendored tokio
//! (userland/vendor/tokio/tests) that need no crate beside tokio, each file
//! as it is, run one test at a time by run::all. A file whose cfg leaves
//! NONOS out (unix, windows, panic = "unwind") gives no tests here.

#![feature(test, custom_test_frameworks)]
#![test_runner(run::all)]

extern crate test;

mod files;
mod run;
