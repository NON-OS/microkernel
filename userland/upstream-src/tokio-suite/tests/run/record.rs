// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The records, on standard output, which the standard library writes out
//! at each newline, so a record is out before a panic aborts the process.

use std::io::Write;

/// One record line; a standard output that is gone is no reason to stop.
pub fn line(text: &str) {
    let _ = writeln!(std::io::stdout(), "{text}");
}

/// A test name as the records carry it: `module::test` as `module/test`,
/// since `nonos_libc_compare` reads a name up to the first colon or space.
pub fn name(raw: &str) -> String {
    raw.replace("::", "/").replace([' ', ':'], "_")
}

/// The first line of a reason, so a record stays one line.
pub fn reason(text: &str) -> String {
    text.lines().next().unwrap_or("").trim().to_owned()
}
