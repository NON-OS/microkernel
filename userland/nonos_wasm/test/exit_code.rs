// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Leaves through proc_exit with the code its first argument names, so the
//! runtime is seen to hand the exit code of a module on as its own.

fn main() {
    let code = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(1);
    std::process::exit(code);
}
