// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The runner of tokio-test: the tests one at a time, in name order, with
//! the RUN, PASS, FAIL, CRASH, SKIP, BATCH and SUMMARY records of the zig-std
//! runner (`userland/nonos_zig/std/runner.zig`), so `nonos_libc_compare` holds
//! them against the Linux run by name.

mod hook;
mod place;
mod record;
mod suite;

pub use suite::all;
